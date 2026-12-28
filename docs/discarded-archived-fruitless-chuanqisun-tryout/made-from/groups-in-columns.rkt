#lang racket/base
;; discarded-archived-fruitless-chuanqisun-tryout: tried and found of no use for us; view only, do not change, fix or build on it
;; Groups set in columns, each whole under its title, so that the tallest column is as short as it can be. It knows only how
;; many things each group has.
(require racket/contract/base racket/list)
(provide (contract-out
          [struct slot ([column exact-nonnegative-integer?] [row exact-nonnegative-integer?])]
          [in-columns (-> (non-empty-listof exact-positive-integer?) exact-positive-integer? (values (listof slot?) exact-positive-integer?))]))

(struct slot (column row) #:transparent)

;; Where each group's title stands, in the order the sizes came (its things follow in the rows below it), and how many rows
;; there are. The largest group is placed first, each in the shortest column so far.
(define (in-columns sizes columns)
  (define-values (placed heights)
    (for/fold ([placed (hash)] [heights (build-list columns (lambda (_) 0))])
              ([i (in-list (sort (range (length sizes)) > #:key (lambda (i) (list-ref sizes i))))])
      (define column (index-of heights (apply min heights)))
      (define row (list-ref heights column))
      (values (hash-set placed i (slot column row)) (list-set heights column (+ row 1 (list-ref sizes i))))))
  (values (for/list ([i (in-range (length sizes))]) (hash-ref placed i)) (apply max heights)))
