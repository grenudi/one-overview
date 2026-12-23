#lang racket/base
;; The circles in a graph with directions: nodes from each of which a way leads to every other and back.
(require racket/contract/base racket/list)
(provide (contract-out [circles (-> (listof (cons/c string? string?)) (listof (listof string?)))]))

(define (circles arrows)
  (define next (for/fold ([next (hash)]) ([a (in-list arrows)]) (hash-update next (car a) (lambda (ids) (cons (cdr a) ids)) '())))
  (define ids (sort (remove-duplicates (append (map car arrows) (map cdr arrows))) string<?))
  (define (reached-from id)
    (let spread ([open (hash-ref next id '())] [seen (hash)])
      (cond [(null? open) seen]
            [(hash-ref seen (car open) #f) (spread (cdr open) seen)]
            [else (spread (append (hash-ref next (car open) '()) (cdr open)) (hash-set seen (car open) #t))])))
  (define reach (for/hash ([id (in-list ids)]) (values id (reached-from id))))
  (define (leads? a b) (hash-ref (hash-ref reach a) b #f))
  (remove-duplicates
   (for/list ([id (in-list ids)] #:when (leads? id id))
     (filter (lambda (other) (and (leads? id other) (leads? other id))) ids))))
