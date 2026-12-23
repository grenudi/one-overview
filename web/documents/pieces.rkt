#lang at-exp racket/base
;; The pieces more than one page uses, each written once: a thing's name, its ties in words, the table of things, the foot.
(require racket/contract/base racket/string "../model/web.rkt" "../renders/markdown.rkt")
(provide (contract-out
          [thing-page (-> string? string?)]
          [group-page (-> string? string?)]
          [home-link (-> web? string? string?)]
          [ties-in-words (-> web? string? string?)]
          [things-table (-> web? (listof string?) string?)]
          [foot (-> string? string?)]))

(define (thing-page id) (string-append "thing-" id ".md"))
(define (group-page id) (string-append "group-" id ".md"))

;; Each piece refuses what the web does not hold, so that a page cannot speak of a thing that is not there.
(define (home-link w id)
  (define t (web-thing w id))
  (md-link (thing-name t) (or (thing-home t) (raise-arguments-error 'home-link "a thing without a home" "name" id))))

;; Its ties both ways, a sentence each: "ikb runs tad".
(define (ties-in-words w id)
  (define (named other) (if (equal? other id) (md-text (thing-name (web-thing w id))) (md-link (thing-name (web-thing w other)) (thing-page other))))
  (define mine (filter (lambda (r) (or (equal? (relation-from r) id) (equal? (relation-to r) id))) (web-relations w)))
  (string-join (for/list ([r (in-list mine)]) (string-append "- " (named (relation-from r)) " " (relation-says r) " " (named (relation-to r)))) "\n"))

(define (things-table w ids)
  (md-table '("Thing" "What it is for" "Sort" "Closer")
            (for/list ([id (in-list ids)])
              (define t (web-thing w id))
              (when (string=? (thing-line t) "") (raise-arguments-error 'things-table "a thing whose home says no line" "name" id))
              (define sort (if (string=? (thing-note t) "") (thing-sort t) (string-append (thing-sort t) ", " (thing-note t))))
              (list (home-link w id) (md-text (thing-line t)) (md-text sort) (md-link "its ties" (thing-page id))))))

(define (foot way-home)
  @string-append{Made from the rows by `make web-pages`; change those, not this page. @md-link["How it works" (string-append way-home "DESIGN.md")]@"\n"})
