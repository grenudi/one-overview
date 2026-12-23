#lang racket/base
;; The layouts that order by what uses what: layers and columns, the ranks they stand on, and the untangling of their rows.
(require rackunit racket/list "../model/web.rkt" "../layout/geometry.rkt" "../layout/placed.rkt" "../layout/path.rkt"
         "../layout/ranks.rkt" "../layout/layers.rkt" "../layout/columns.rkt" "../layout/untangled.rkt"
         "../layout/straight.rkt" "samples.rkt")

(define (x-of p id) (point-x (box-at-middle (box-of p id))))
(define (y-of p id) (point-y (box-at-middle (box-of p id))))
(define (apart? p) (for/and ([pair (in-combinations (hash-values (placed-boxes p)) 2)]) (zero? (overlap (first pair) (second pair)))))

(test-case "each thing ranks before what it uses, and a circle of use still ends"
  (define rank (ranks small))
  (check-true (< (hash-ref rank "notes") (hash-ref rank "plane")))
  (check-true (< (hash-ref rank "saw") (hash-ref rank "plane") (hash-ref rank "words")))
  (define round (make-web kinds (map a-thing '("a" "b")) (list (one "a" "runs" "b") (one "b" "runs" "a")) '()))
  (check-equal? (sort (hash-values (ranks round)) <) '(0 1)))

(test-case "layers: each thing above what it uses, no circles, no box on another, the same twice"
  (define p (layers small size))
  (for ([r (in-list relations)]) (check-true (< (y-of p (relation-from r)) (y-of p (relation-to r)))))
  (check-equal? (placed-circles p) '())
  (check-true (apart? p))
  (check-equal? (placed-boxes (layers small size)) (placed-boxes p)))

(test-case "layers: a rank too wide for the picture stands in several rows"
  (define many (make-web '() (for/list ([i (in-range 40)]) (a-thing (format "t~a" i))) '() '()))
  (define p (layers many size))
  (check-true (> (length (remove-duplicates (for/list ([id (in-hash-keys (placed-boxes p))]) (y-of p id)))) 1))
  (check-true (apart? p)))

(test-case "columns: one for each group, a circle around each, and no stranger in one"
  (define p (columns small size))
  (check-equal? (x-of p "saw") (x-of p "plane"))
  (check-true (< (x-of p "plane") (x-of p "words") (x-of p "notes")))
  (check-true (< (y-of p "saw") (y-of p "plane")))
  (check-equal? (map cluster-members (placed-circles p)) '(("saw" "plane") ("words") ("notes" "plan" "trial")))
  (check-equal? (intruders p) '())
  (check-true (apart? p)))

(test-case "columns: nothing to show for one group, or for a thing in none"
  (check-false (columns line-of-three size))
  (check-false (columns (make-web kinds things relations (take clusters 2)) size)))

(test-case "rows are put in the order in which their links cross least"
  (define w (make-web kinds (map a-thing '("a" "b" "c" "d")) (list (one "a" "runs" "d") (one "b" "runs" "c")) '()))
  (define (place rows)
    (placed w (for*/hash ([(row i) (in-parallel rows (in-naturals))] [(id j) (in-parallel row (in-naturals))])
                (values id (box-at (point (* 100 j) (* 100 i)) 40 20)))
            '()))
  (define rows '(("a" "b") ("c" "d")))
  (check-equal? (crossings (place rows) (straight (place rows))) 1)
  (define best (untangled w rows place x-of))
  (check-equal? (crossings best (straight best)) 0))
