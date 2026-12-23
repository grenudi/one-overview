#lang racket/base
;; dry, asked of the ties: does one thing take what another knows in two ways, which can then say two things?
(require racket/contract/base racket/list "../model/web.rkt" "judgement.rkt")
(provide (contract-out [two-routes judgement?]))

;; Needs between the same two, in the same direction, side by side: a relation may hold several ties, or there are several.
(define (pairs w r)
  (group-by (lambda (one) (cons (relation-from one) (relation-to one))) (needs w r)))
(define (kinds-in ones r)
  (remove-duplicates (filter (lambda (k) (member k (roles-needs r))) (append-map (lambda (one) (map tie-kind (relation-ties one))) ones))))

(define two-routes
  (judgement
   "two-routes" "One thing needed by two routes" "dry" "principles"
   "Every piece of knowledge has one authoritative home. A thing that is built into another and also started by it is there twice, at two versions."
   'look "The principle does not speak of versions; this is our reading of it. Two routes to one and the same release would do no harm."
   needs
   (lambda (w r)
     (for/list ([ones (in-list (pairs w r))] #:when (pair? (cdr (kinds-in ones r))))
       (define-values (from to) (values (relation-from (first ones)) (relation-to (first ones))))
       (sign ones
             (string-append from " needs " to " in two ways: it " (kind-says (web-kind w (first (kinds-in ones r)))) " it and it "
                            (kind-says (web-kind w (second (kinds-in ones r)))) " it.")
             "Are both the same release? If they can differ, one route is enough.")))))
