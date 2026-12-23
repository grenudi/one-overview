#lang racket/base
;; The ways of running links, and what can be wrong with a way: it runs over a third thing, or it crosses another.
(require rackunit racket/list "../model/web.rkt" "../layout/geometry.rkt" "../layout/placed.rkt" "../layout/path.rkt"
         "../layout/curved.rkt" "../layout/straight.rkt" "../layout/lanes.rkt" "samples.rkt")

(define (ran-over runs) (map cdr (misleading in-a-line runs)))

(test-case "a straight link runs over what stands between its ends; a curve and a lane go around it"
  (check-equal? (ran-over (straight in-a-line)) '("b"))
  (check-equal? (ran-over (curved in-a-line)) '())
  (check-equal? (ran-over (lanes in-a-line)) '()))

(test-case "lanes run only across and down, from one box to the other"
  (define points (bent-points (run-path (first (lanes in-a-line)))))
  (for ([a (in-list points)] [b (in-list (cdr points))])
    (check-true (or (= (point-x a) (point-x b)) (= (point-y a) (point-y b)))))
  (check-true (in-box? (first points) (box-of in-a-line "a")))
  (check-true (in-box? (last points) (box-of in-a-line "c"))))

(test-case "two links between the same things do not lie on each other, however they run"
  (define w (make-web kinds (map a-thing '("a" "b")) (list (one "a" "runs" "b") (one "b" "follows" "a")) '()))
  (define two (placed w (hash "a" (box-at (point 0 0) 80 30) "b" (box-at (point 0 200) 80 30)) '()))
  (for ([router (in-list (list curved straight lanes))])
    (define runs (router two))
    (check-equal? (map run-relation runs) (web-relations w))
    (check-equal? (crossings two runs) 0)))

(test-case "a way can be walked, and a crossing is counted once"
  (check-equal? (along (bent (list (point 0 0) (point 10 0) (point 10 10))) 1/2) (point 10 0))
  (check-equal? (along (curve (point 0 0) (point 10 0) (point 20 0)) 1/2) (point 10 0))
  (check-equal? (first (path-dots (curve (point 0 0) (point 5 5) (point 10 0)))) (point 0.0 0.0))
  (define w (make-web kinds (map a-thing '("a" "b" "c" "d")) (list (one "a" "runs" "b") (one "c" "runs" "d")) '()))
  (define crossed
    (placed w (hash "a" (box-at (point 0 0) 10 10) "b" (box-at (point 100 100) 10 10)
                    "c" (box-at (point 100 0) 10 10) "d" (box-at (point 0 100) 10 10))
            '()))
  (check-equal? (crossings crossed (straight crossed)) 1))
