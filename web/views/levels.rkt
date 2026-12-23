#lang racket/base
;; What of the web is shown at each level of detail. Pure: a web in, a web out.
(require racket/contract/base racket/list racket/set "../model/web.rkt")
(provide (contract-out
          [as-clusters (-> web? web?)]
          [around-cluster (-> web? string? web?)]
          [around-thing (-> web? string? web?)]))

;; Every cluster as one thing, and the relations between their own things counted, a kind at a time.
(define (as-clusters w)
  (define cluster-of (for*/hash ([c (in-list (web-clusters w))] [id (in-list (cluster-own c))]) (values id (cluster-id c))))
  (define across
    (for*/list ([r (in-list (web-relations w))]
                [from (in-value (hash-ref cluster-of (relation-from r) #f))]
                [to (in-value (hash-ref cluster-of (relation-to r) #f))]
                #:when (and from to (not (equal? from to))))
      (relation from (relation-kind r) (relation-says r) to (relation-count r))))
  (make-web
   (for/list ([c (in-list (web-clusters w))])
     (thing (cluster-id c) (cluster-title c) (cluster-line c) "group" "cluster" "" #f))
   (for/list ([same (in-list (group-by (lambda (r) (list (relation-from r) (relation-kind r) (relation-to r))) across))])
     (struct-copy relation (first same) [count (apply + (map relation-count same))]))
   '()))

;; One cluster's things and every thing they are related to, with the relations that touch the cluster.
(define (around-cluster w id) (touching w (list->set (cluster-members (web-cluster w id)))))

;; One thing with all its relations.
(define (around-thing w id) (touching w (set (thing-id (web-thing w id)))))

(define (touching w core)
  (define relations
    (filter (lambda (r) (or (set-member? core (relation-from r)) (set-member? core (relation-to r)))) (web-relations w)))
  (define shown
    (for/fold ([all core]) ([r (in-list relations)]) (set-add (set-add all (relation-from r)) (relation-to r))))
  (define (kept ids) (filter (lambda (id) (set-member? shown id)) ids))
  (make-web
   (filter (lambda (t) (set-member? shown (thing-id t))) (web-things w))
   relations
   (for/list ([c (in-list (web-clusters w))] #:unless (null? (kept (cluster-members c))))
     (struct-copy cluster c [own (kept (cluster-own c))] [members (kept (cluster-members c))]))))
