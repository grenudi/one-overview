#lang racket/base
;; discarded-archived-fruitless-chuanqisun-tryout: tried and found of no use for us; view only, do not change, fix or build on it
;; The web as the rows Continuous UI's page reads (web/continuous-ui): each thing with its words, its place and its counts,
;; the groups, and the ties. What is shown of them, and how, is that page's alone. Every number is a count of ties here.
(require json racket/contract/base racket/list racket/set "../model/web.rkt" "../layout/groups-in-columns.rkt")
(provide (contract-out
          [continuous-rows (-> web? #:page-of (-> string? string?) #:now string? string?)]
          [counts-of (-> web? string? (listof exact-nonnegative-integer?))]))

(define columns 3)
;; The room of one thing, in the page's own measure; its smallest card is 106 by 26.
(define cell-width 148)
(define cell-height 39)

;; What is counted of a thing, in the order counts-of gives it: short, for a button, and whole.
(define counted
  '(("by" "Used by" "Things that use it")
    ("uses" "Uses" "Things it uses")
    ("far" "Far" "Things that stand on it, near or far")
    ("kinds" "Kinds" "Kinds of tie it has")
    ("groups" "Groups" "Groups its ties reach")))

(define (counts-of w id)
  (define relations (web-relations w))
  (define (others near far) (list->set (for/list ([r (in-list relations)] #:when (equal? (near r) id)) (far r))))
  (define uses (others relation-from relation-to))
  (define used-by (others relation-to relation-from))
  (define mine (filter (lambda (r) (member id (list (relation-from r) (relation-to r)))) relations))
  (list (set-count used-by)
        (set-count uses)
        (set-count (standing-on relations id))
        (length (remove-duplicates (append-map (lambda (r) (map tie-kind (relation-ties r))) mine)))
        (length (remove-duplicates (map (lambda (other) (cluster-id (own-group w other))) (set->list (set-union uses used-by)))))))

;; All that would feel a change of it: what uses it, what uses that, and so on.
(define (standing-on relations id)
  (let loop ([found (set)] [ahead (list id)])
    (define next
      (remove-duplicates
       (for/list ([r (in-list relations)]
                  #:when (and (member (relation-to r) ahead) (not (equal? (relation-from r) id)) (not (set-member? found (relation-from r)))))
         (relation-from r))))
    (if (null? next) found (loop (set-union found (list->set next)) next))))

(define (own-group w id) (findf (lambda (c) (member id (cluster-own c))) (web-clusters w)))
(define (ties-count w id)
  (for/sum ([r (in-list (web-relations w))] #:when (member id (list (relation-from r) (relation-to r)))) (length (relation-ties r))))
(define (most-tied w ids) (argmax (lambda (id) (ties-count w id)) ids))

;; page-of: the address of a thing's own page. now: the address of how each place stands (renders/now.rkt).
(define (continuous-rows w #:page-of page-of #:now now)
  (define groups (filter (lambda (c) (pair? (cluster-own c))) (web-clusters w)))
  (define-values (slots rows) (in-columns (map (lambda (g) (length (cluster-own g))) groups) columns))
  (define (x-of s) (exact->inexact (+ 16 (* cell-width (+ 1/2 (slot-column s))))))
  (define (y-of s below) (exact->inexact (* cell-height (+ 1/2 (slot-row s) below))))
  (define kinds (map kind-id (web-kinds w)))
  (string-append
   (jsexpr->string
    (hasheq
     '$schema "../../schema/things.schema.json" ; made from src/things.rs, whose test holds this file to it
     'now now
     'world (list (+ 32 (* columns cell-width)) (* rows cell-height))
     'cell (list cell-width cell-height)
     'centre (most-tied w (map thing-id (web-things w)))
     'tour (for/list ([g (in-list groups)]) (most-tied w (cluster-own g)))
     'counts (for/list ([c (in-list counted)]) (hasheq 'sym (first c) 'code (second c) 'name (third c)))
     'groups (for/list ([g (in-list groups)] [s (in-list slots)])
               (hasheq 'id (cluster-id g) 'title (cluster-title g) 'x (x-of s) 'y (y-of s 0)))
     'kinds (for/list ([k (in-list (web-kinds w))]) (hasheq 'says (kind-says k) 'means (kind-means k)))
     'things (for*/list ([(g i) (in-indexed groups)] [(id below) (in-indexed (cluster-own g))])
               (define t (web-thing w id))
               (define s (list-ref slots i))
               (hasheq 'id id 'name (thing-name t) 'line (thing-line t) 'sort (thing-sort t) 'nature (thing-nature t) 'note (thing-note t)
                       'group i
                       'also (for/list ([c (in-list (web-clusters w))] #:when (and (member id (cluster-members c)) (not (eq? c g)))) (cluster-title c))
                       'x (x-of s) 'y (y-of s (add1 below))
                       'counts (counts-of w id)
                       'home (or (thing-home t) (json-null)) 'site (thing-site t) 'page (page-of id)))
     'ties (for*/list ([r (in-list (web-relations w))] [t (in-list (relation-ties r))])
             (list (relation-from r) (relation-to r) (index-of kinds (tie-kind t))))))
   "\n"))
