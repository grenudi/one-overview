#lang racket/base
;; The flat layout: no two of its links cross but those it names, none runs over a thing, and it is the same every time.
(require rackunit racket/list "../model/web.rkt" "../layout/geometry.rkt" "../layout/placed.rkt" "../layout/path.rkt" "../layout/flat.rkt"
         "../layout/side-by-side.rkt" "samples.rkt")

(define (web-of-links . pairs)
  (make-web kinds (map a-thing (remove-duplicates (append* pairs))) (for/list ([p (in-list pairs)]) (one (first p) "runs" (second p))) '()))
(define (apart? p) (for/and ([pair (in-combinations (hash-values (placed-boxes p)) 2)]) (zero? (overlap (first pair) (second pair)))))
(define (fitting p) (filter (lambda (r) (not (member (run-relation r) (laid-unfit p)))) (laid-runs p)))

(define (true-to-its-word? p)
  (check-equal? (crossings p (fitting p)) 0)
  (check-equal? (misleading p (laid-runs p)) '())
  (check-equal? (map run-relation (laid-runs p)) (web-relations (placed-web p)))
  (check-true (apart? p)))

(test-case "a web that can be drawn flat is, with things that have no links beside it"
  (define p (flat small size))
  (true-to-its-word? p)
  (check-equal? (laid-unfit p) '())
  (check-equal? (hash-count (placed-boxes p)) (length things)))

(test-case "three programs on the same three libraries: one link does not fit, and it is named"
  (define p (flat (apply web-of-links (for*/list ([a '("lab" "layer" "bringup")] [b '("args" "manifest" "maker")]) (list a b))) size))
  (true-to-its-word? p)
  (check-equal? (length (laid-unfit p)) 1))

(test-case "what is used most stands lowest of the things that are tied"
  (define p (flat (web-of-links '("a" "words") '("b" "words") '("c" "words") '("a" "b") '("a" "c") '("a" "d") '("a" "e")) size))
  (define (height id) (point-y (box-at-middle (box-of p id))))
  (check-true (andmap (lambda (id) (> (height "words") (height id))) '("a" "b" "c" "d" "e"))))

(test-case "links both ways and in two ways stand side by side"
  (define w (make-web kinds (map a-thing '("a" "b")) (list (one "a" "runs" "b") (one "b" "runs" "a") (one "a" "built-with" "b")) '()))
  (true-to-its-word? (flat w size)))

(test-case "a web without links, and one of parts that nothing ties"
  (true-to-its-word? (flat (make-web kinds (map a-thing '("a" "b" "c" "d" "e" "f" "g" "h")) '() '()) size))
  (true-to-its-word? (flat (web-of-links '("a" "b") '("c" "d") '("d" "e") '("e" "c")) size)))

(test-case "its runs are its own, and the same twice; another layout has none"
  (check-equal? (as-laid (flat small size)) (laid-runs (flat small size)))
  (check-false (as-laid in-a-line)))

(test-case "side by side: answers in order, and a failure is not lost"
  (check-equal? (side-by-side add1 '(1 2 3)) '(2 3 4))
  (check-exn #rx"not this one" (lambda () (side-by-side (lambda (n) (if (= n 2) (error "not this one") n)) '(1 2 3)))))
