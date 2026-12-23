#lang racket/base
;; A graph for working in: its nodes are numbers, and for each a whole number holds its neighbours, a bit for each. So a set
;; of nodes is one number, and asking what two sets share is one step. Those who ask from outside give links and get links.
;; No contracts here, for this runs in the innermost loops: the modules that use it hold theirs at their edges.
(require racket/list "links.rkt")
(provide numbered near->links bit in-set? without set->list how-many lowest union-of)

;; The names in order, and the neighbours of each.
(define (numbered links)
  (define names (list->vector (nodes links)))
  (define place (for/hash ([id (in-vector names)] [i (in-naturals)]) (values id i)))
  (define near (make-vector (vector-length names) 0))
  (define (also! a b) (vector-set! near a (bitwise-ior (vector-ref near a) (bit b))))
  (for ([l (in-list links)])
    (define-values (a b) (values (hash-ref place (car l)) (hash-ref place (cdr l))))
    (also! a b)
    (also! b a))
  (values names near))

(define (near->links names near)
  (for*/list ([(others id) (in-indexed near)] [other (in-list (set->list others))] #:when (< id other))
    (link (vector-ref names id) (vector-ref names other))))

(define (bit i) (arithmetic-shift 1 i))
(define (in-set? i set) (bitwise-bit-set? set i))
(define (without set gone) (bitwise-and set (bitwise-not gone)))
(define (lowest set) (sub1 (integer-length (bitwise-and set (- set)))))
(define (set->list set)
  (let next ([set set]) (if (eqv? 0 set) '() (let ([i (lowest set)]) (cons i (next (bitwise-xor set (bit i))))))))
(define (how-many set) (let count ([set set] [n 0]) (if (eqv? 0 set) n (count (bitwise-and set (sub1 set)) (add1 n)))))
;; What f gives for each of a set, all in one set.
(define (union-of f set) (for/fold ([all 0]) ([i (in-list (set->list set))]) (bitwise-ior all (f i))))
