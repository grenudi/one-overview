#lang racket/base
;; What of the web is shown at each level of detail. Pure: a web in, a web out.
(require racket/contract/base racket/list racket/set "../model/web.rkt")
(provide (contract-out
          [as-clusters (-> web? web?)]
          [around-cluster (-> web? string? web?)]
          [around-thing (-> web? string? web?)]
          [among (-> web? (non-empty-listof string?) web?)]))

;; Every cluster as one thing, and between two of them one relation, with every kind of tie their own things have, counted.
(define (as-clusters w)
  (define cluster-of (for*/hash ([c (in-list (web-clusters w))] [id (in-list (cluster-own c))]) (values id (cluster-id c))))
  (define across
    (for*/list ([r (in-list (web-relations w))]
                [from (in-value (hash-ref cluster-of (relation-from r) #f))]
                [to (in-value (hash-ref cluster-of (relation-to r) #f))]
                #:when (and from to (not (equal? from to))))
      (relation from to (relation-ties r))))
  (define (counted ties)
    (for*/list ([k (in-list (web-kinds w))]
                [count (in-value (for/sum ([t (in-list ties)] #:when (equal? (tie-kind t) (kind-id k))) (tie-count t)))]
                #:when (positive? count))
      (tie (kind-id k) count)))
  (make-web
   (web-kinds w)
   (for/list ([c (in-list (web-clusters w))])
     (thing (cluster-id c) (cluster-title c) (cluster-line c) "group" "cluster" "" #f ""))
   (for/list ([same (in-list (group-by (lambda (r) (cons (relation-from r) (relation-to r))) across))])
     (struct-copy relation (first same) [ties (counted (append-map relation-ties same))]))
   '()))

;; One cluster's things and every thing they are related to, with the relations that touch the cluster.
(define (around-cluster w id) (touching w (list->set (cluster-members (web-cluster w id)))))

;; One thing with all its relations.
(define (around-thing w id) (touching w (set (thing-id (web-thing w id)))))

;; Some things and what ties them to each other, and nothing else.
(define (among w ids)
  (define core (list->set ids))
  (shown-of w core (filter (lambda (r) (and (set-member? core (relation-from r)) (set-member? core (relation-to r)))) (web-relations w))))

(define (touching w core)
  (define relations
    (filter (lambda (r) (or (set-member? core (relation-from r)) (set-member? core (relation-to r)))) (web-relations w)))
  (define shown
    (for/fold ([all core]) ([r (in-list relations)]) (set-add (set-add all (relation-from r)) (relation-to r))))
  (shown-of w shown relations))

(define (shown-of w shown relations)
  (define (kept ids) (filter (lambda (id) (set-member? shown id)) ids))
  (make-web
   (web-kinds w)
   (filter (lambda (t) (set-member? shown (thing-id t))) (web-things w))
   relations
   (for/list ([c (in-list (web-clusters w))] #:unless (null? (kept (cluster-members c))))
     (struct-copy cluster c [own (kept (cluster-own c))] [members (kept (cluster-members c))]))))
