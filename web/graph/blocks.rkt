#lang racket/base
;; A graph's blocks: the parts that no single node holds together. Whether a graph can be drawn flat, and what stands in the
;; way, is settled in each block by itself.
(require racket/contract/base racket/list "links.rkt" "numbered.rkt")
(provide blocks-near
         (contract-out [blocks (-> (listof link/c) (listof (listof link/c)))]))

(define (blocks links)
  (define-values (names near) (numbered links))
  (map (lambda (block) (near->links names block)) (blocks-near near)))

;; Each block as neighbours again. By Hopcroft and Tarjan: going down, each node learns how far up its part of the graph
;; reaches; where that is no further than the node itself, the links met since form a block.
(define (blocks-near near)
  (define size (vector-length near))
  (define depth (make-vector size #f))
  (define reach (make-vector size 0))
  (define met '())
  (define found '())
  (define (reaches! id level) (when (< level (vector-ref reach id)) (vector-set! reach id level)))
  (define (take-block! from to)
    (define block (make-vector size 0))
    (define (also! a b) (vector-set! block a (bitwise-ior (vector-ref block a) (bit b))))
    (let take ()
      (define l (car met))
      (set! met (cdr met))
      (also! (car l) (cdr l))
      (also! (cdr l) (car l))
      (unless (and (= from (car l)) (= to (cdr l))) (take)))
    (set! found (cons block found)))
  (define (down! id above level)
    (vector-set! depth id level)
    (vector-set! reach id level)
    (for ([next (in-list (set->list (vector-ref near id)))] #:unless (eqv? next above))
      (define there (vector-ref depth next))
      (cond
        [(not there)
         (set! met (cons (cons id next) met))
         (down! next id (add1 level))
         (reaches! id (vector-ref reach next))
         (when (>= (vector-ref reach next) level) (take-block! id next))]
        [(< there level)
         (set! met (cons (cons id next) met))
         (reaches! id there)])))
  (for ([id (in-range size)] #:unless (or (vector-ref depth id) (eqv? 0 (vector-ref near id)))) (down! id #f 0))
  (reverse found))
