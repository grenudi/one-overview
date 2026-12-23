#lang racket/base
;; Columns: one for each group, in the groups' order, and in each the things that come first stand above what they use, on
;; the same height across all columns. A thing stands in its own group's column; a second group it lies in too is not drawn.
;; A web of one group or none has no columns to show.
(require racket/contract/base racket/list "../model/web.rkt" "geometry.rkt" "placed.rkt" "ranks.rkt" "untangled.rkt")
(provide (contract-out [columns (-> web? size-of/c (or/c placed? #f))]))

(define beside 110)
(define below 52)
(define between-ranks 46)

(define (columns w size-of)
  (define groups (filter (lambda (c) (pair? (cluster-own c))) (web-clusters w)))
  (define circles (for/list ([c (in-list groups)]) (struct-copy cluster c [members (cluster-own c)])))
  (define grouped (append-map cluster-own groups))
  (define everyone (map thing-id (web-things w)))
  (and (> (length groups) 1)
       (null? (remove* grouped everyone))
       (stood-in-cells w size-of (map cluster-own groups) circles)))

;; A cell is what stands in one column on one rank; only within a cell is the order free.
(define (stood-in-cells w size-of members circles)
  (define rank (ranks w))
  (define size (for/hash ([t (in-list (web-things w))]) (values (thing-id t) (size-of t))))
  (define cells (append-map (lambda (ids) (group-by (lambda (id) (hash-ref rank id)) ids)) members))
  (define tops (rank-tops rank cells))
  (define middles (column-middles members size))
  (define (place cells)
    (placed w
            (for*/hash ([cell (in-list cells)] [(id i) (in-parallel cell (in-naturals))])
              (values id (box-at (point (hash-ref middles id) (+ (hash-ref tops (hash-ref rank id)) (* below i))) (car (hash-ref size id)) (cdr (hash-ref size id)))))
            circles))
  (untangled w cells place (lambda (p id) (point-y (box-at-middle (box-of p id))))))

;; The middle of each thing's column: a column is as wide as its widest thing.
(define (column-middles members size)
  (for/fold ([middles (hash)] [left 0] #:result middles) ([ids (in-list members)])
    (define wide (apply max (map (lambda (id) (car (hash-ref size id))) ids)))
    (values (for/fold ([middles middles]) ([id (in-list ids)]) (hash-set middles id (+ left (/ wide 2)))) (+ left wide beside))))

;; Where each rank begins: below the fullest cell of the rank before it.
(define (rank-tops rank cells)
  (define (rank-of cell) (hash-ref rank (car cell)))
  (for/fold ([tops (hash)] [top 0] #:result tops) ([r (in-range (add1 (apply max 0 (hash-values rank))))])
    (define fullest (apply max 0 (for/list ([cell (in-list cells)] #:when (= r (rank-of cell))) (length cell))))
    (values (hash-set tops r top) (+ top (* below fullest) between-ranks))))
