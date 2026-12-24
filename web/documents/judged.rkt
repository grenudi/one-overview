#lang at-exp racket/base
;; What the judgements found, as a page to read: each principle asked, what it looked at, each finding with its reasons, how sure it
;; is and how it stands; and apart from these, what the flat drawing says and does not say.
(require racket/contract/base racket/list racket/string
         "../model/web.rkt" "../judgements/judgement.rkt" "../renders/markdown.rkt" "pieces.rkt")
(provide (contract-out
          [page-of-findings (-> web? roles? (listof judgement?) (listof finding?) #:picture (or/c string? #f)
                                #:flatness (listof (list/c string? exact-nonnegative-integer? exact-nonnegative-integer? exact-nonnegative-integer?))
                                #:way-home string? string?)]
          [finding->jsexpr (-> finding? (listof hash?))]
          [against (-> (listof finding?) (listof relation?))]
          [concerned (-> (listof finding?) (listof string?))]))

(define canon "https://github.com/creation-guidelines/software-engineering-canon/blob/main/docs/")

;; The relations a picture marks: all but those somebody said are right as they are.
(define (against findings) (append-map (lambda (f) (sign-relations (finding-sign f))) (filter (lambda (f) (not (right? f))) findings)))
(define (right? f) (and (finding-known f) (equal? (known-stands (finding-known f)) "right")))

(define (concerned findings)
  (remove-duplicates (append-map (lambda (f) (append-map (lambda (r) (list (relation-from r) (relation-to r))) (sign-relations (finding-sign f)))) findings)))

(define (page-of-findings w r judgements findings #:picture picture #:flatness flatness #:way-home way-home)
  @string-append{# What our principles say of this web

Principles of our canon, asked of the ties between our things. A finding is a question with reasons, not a sentence. Each says how sure it is and what would settle it.

@(if picture (string-append (md-image "The findings, in red, among the things they concern" picture) "\n\n") "")@(string-join (map (lambda (j) (section w r j (filter (lambda (f) (eq? (finding-judgement f) j)) findings))) judgements) "\n\n")

## What cannot be drawn flat

The layout "flat" draws a web so that no two links cross. Where that cannot be, the links between the fewest pairs of things that stand in the way are laid over the rest and marked in yellow. Fewer would not do; which pairs they are is often one choice among several. Where a picture is too thick for that, few are left out instead of the fewest, and the table says how many surely must be.

@(md-table '("Picture" "Links" "Cannot be drawn without crossing")
           (for/list ([row (in-list flatness)]) (list (md-text (first row)) (number->string (second row)) (how-many-cross (third row) (fourth row)))))

**This is a weak sign, and no finding.** Three programs that each stand on the same three libraries cannot be drawn flat, and that is good sharing. So a yellow link asks for a look at how much is shared there, and says nothing against anybody. How this was tested on our own things: `tad q row --id crossings-and-design`.

## When you know better

A finding that is right as it is, or that is being changed, is said with its reason, and is then shown with it: `ikb help known-finding`. When the finding is gone, the check asks for that row to be taken out.

@foot[way-home]
})

(define (how-many-cross left-out at-least)
  (if (= left-out at-least) (number->string left-out) (format "~a or fewer, at least ~a" left-out at-least)))

(define (section w r j found)
  @string-append{## @(judgement-title j)

@(judgement-rule j) From the canon: @md-link[(judgement-principle j) (string-append canon (judgement-kept-in j) ".md")].

Looked at @(number->string (length ((judgement-looks-at j) w r))) ties, found @(if (null? found) "nothing" (number->string (length found))). How sure: @(if (eq? (judgement-sure j) 'broken) "against the principle as it is written." "worth a look.") @(judgement-why-sure j)@(string-append* (map one-finding found))})

(define (one-finding f)
  (define s (finding-sign f))
  @string-append{


- **@md-text[(sign-says s)]** What would settle it: @(sign-settles s) *@(how-it-stands (finding-known f))*})

(define (how-it-stands k)
  (cond
    [(not k) "New: nobody has said how it stands."]
    [else
     (string-append (if (equal? (known-stands k) "right") "Right as it is" "To change") ", said on " (known-said-on k) ": " (md-text (known-why k))
                    (if (known-tracked-at k) (string-append " Tracked at " (md-text (known-tracked-at k)) ".") ""))]))

;; For the page to click: a finding for each of its ties.
(define (finding->jsexpr f)
  (define s (finding-sign f))
  (for/list ([r (in-list (sign-relations s))])
    (hasheq 'from (relation-from r) 'to (relation-to r) 'principle (judgement-principle (finding-judgement f))
            'says (sign-says s) 'settles (sign-settles s) 'stands (regexp-replace* #rx"\\\\" (how-it-stands (finding-known f)) ""))))
