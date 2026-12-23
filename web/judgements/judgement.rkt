#lang racket/base
;; A judgement: a principle of the canon, asked of a web of relations. It says which principle it is and where that is kept, what
;; it looked at, what it found with the very ties, how sure that is, and what would settle it. A judgement reads the model and
;; knows no picture. The canon owns the principle; which things are tools and which ties are needs is told by whoever has the web,
;; so that another web can be asked the same.
(require racket/contract/base racket/list "../model/web.rkt")

;; tools, bundles: sorts of thing. needs: kinds of tie without which the first cannot be built, run, tested or released.
(struct roles (tools bundles needs) #:transparent)
;; principle: its id in the canon; kept-in: the canon's page that holds it. rule: the part of it that is asked here.
;; sure: 'broken when a finding is against the rule as it is written, 'look when it may be right. why-sure: what that rests on.
;; looks-at: web, roles -> the relations it weighs. finds: web, roles -> signs.
(struct judgement (id title principle kept-in rule sure why-sure looks-at finds))
;; What a judgement saw: the relations, that in words, and what would settle it.
(struct sign (relations says settles) #:transparent)
;; What somebody said of a finding: right as it is, or to change, and where that is tracked, or #f.
(struct known (judgement from to stands why tracked-at said-on) #:transparent)
(struct finding (judgement sign known) #:transparent)

(define (judged judgements w r knowns)
  (for*/list ([j (in-list judgements)] [s (in-list ((judgement-finds j) w r))])
    (finding j s (findf (lambda (k) (about? k j s)) knowns))))

(define (about? k j s)
  (and (equal? (known-judgement k) (judgement-id j))
       (ormap (lambda (r) (and (equal? (relation-from r) (known-from k)) (equal? (relation-to r) (known-to k)))) (sign-relations s))))

;; What was said of findings that are found no more: to be taken out, or the reasons outlive what they were given for.
(define (found-no-more knowns findings) (remove* (filter-map finding-known findings) knowns))

(define ((sort-among sorts) w id) (and (member (thing-sort (web-thing w id)) (sorts)) #t))
(define (tool? w r id) ((sort-among (lambda () (roles-tools r))) w id))
(define (bundle? w r id) ((sort-among (lambda () (roles-bundles r))) w id))
(define (needs-of r relation) (filter (lambda (t) (member (tie-kind t) (roles-needs r))) (relation-ties relation)))
(define (needs w r) (filter (lambda (one) (pair? (needs-of r one))) (web-relations w)))
;; "saw runs plane"
(define (in-words w relation)
  (string-append (relation-from relation) " " (kind-says (web-kind w (tie-kind (first (relation-ties relation))))) " " (relation-to relation)))

(define asks/c (-> web? roles? list?))
(provide
 (contract-out
  [struct roles ([tools (listof string?)] [bundles (listof string?)] [needs (listof string?)])]
  [struct judgement ([id string?] [title string?] [principle string?] [kept-in string?] [rule string?] [sure (or/c 'broken 'look)]
                     [why-sure string?] [looks-at asks/c] [finds asks/c])]
  [struct sign ([relations (non-empty-listof relation?)] [says string?] [settles string?])]
  [struct known ([judgement string?] [from string?] [to string?] [stands (or/c "right" "to-change")] [why string?]
                 [tracked-at (or/c string? #f)] [said-on string?])]
  [struct finding ([judgement judgement?] [sign sign?] [known (or/c known? #f)])]
  [judged (-> (listof judgement?) web? roles? (listof known?) (listof finding?))]
  [found-no-more (-> (listof known?) (listof finding?) (listof known?))]
  [tool? (-> web? roles? string? boolean?)]
  [bundle? (-> web? roles? string? boolean?)]
  [needs (-> web? roles? (listof relation?))]
  [in-words (-> web? relation? string?)]))
