#lang racket/base
;; What every layout rests on tells no untruth: no box on another, nothing inside a circle it does not lie in, and the same
;; web twice is the same picture.
(require rackunit racket/list "../model/web.rkt" "../layout/geometry.rkt" "../layout/placed.rkt" "../layout/path.rkt"
         "../layout/sprung.rkt" "../layout/curved.rkt" "../layout/straight.rkt" "../layout/scene.rkt" "samples.rkt")

(define sprung-small ((sprung 1.6 110) small size))
(define boxes (hash-values (placed-boxes sprung-small)))

(check-equal? (hash-count (placed-boxes sprung-small)) (length things))
(check-equal? (intruders sprung-small) '())
(for ([pair (in-combinations boxes 2)]) (check-equal? (overlap (first pair) (second pair)) 0))
(check-equal? (placed-boxes ((sprung 1.6 110) small size)) (placed-boxes sprung-small))
(check-equal? (hash-count (placed-boxes ((sprung 1.6 110) (make-web '() '() '() '()) size))) 0)

(test-case "an intruder is seen"
  (define moved (hash-set (placed-boxes sprung-small) "notes" (box-of sprung-small "saw")))
  (check-not-false (member '("notes" . "tools") (intruders (placed small moved (placed-circles sprung-small))))))

(test-case "a layout that draws no circles has no intruders"
  (check-equal? (intruders (placed small (placed-boxes sprung-small) '())) '()))

(test-case "every link has its way, and speaks only when it has words"
  (define (words r) (and (equal? (tie-kind (car (relation-ties r))) "runs") (cons 30 12)))
  (define s (compose-scene sprung-small (curved sprung-small) (measure size size words)))
  (check-equal? (length (scene-routes s)) (length relations))
  (check-equal? (map (lambda (r) (tie-kind (car (relation-ties (route-relation r))))) (filter route-words (scene-routes s))) '("runs"))
  (check-equal? (box-at-width (route-words (findf route-words (scene-routes s)))) 30))

(test-case "a picture in which a circle holds a stranger is refused, were it only by a box's edge"
  (define two (make-web '() (map a-thing '("in" "out")) '() (list (cluster "c" "C" "" '("in") '("in")))))
  (define (with-out-at x) (placed two (hash "in" (box-at (point 0 0) 40 20) "out" (box-at (point x 0) 200 20)) (web-clusters two)))
  (define no-words (measure size size (lambda (_) #f)))
  (check-equal? (intruders (with-out-at 150)) '())
  (check-equal? (intruders (with-out-at 130)) '(("out" . "c")))
  (check-exn #rx"stands in a circle" (lambda () (compose-scene (with-out-at 130) '() no-words))))

(test-case "geometry"
  (define square (list (point 0 0) (point 10 0) (point 10 10) (point 0 10)))
  (check-equal? (length (hull (cons (point 5 5) square))) 4)
  (check-true (< (how-far-out (hull square) (point 5 5)) 0))
  (check-equal? (how-far-out (hull square) (point 14 5)) 4.0)
  (check-equal? (edge-point (box-at (point 0 0) 10 4) (point 100 0)) (point 5.0 0))
  (check-equal? (overlap (box-at (point 0 0) 10 10) (box-at (point 5 0) 10 10)) 50))

(test-case "what goes through a box and what only touches it: across, down, a point, aslant"
  (define box (box-at (point 0 0) 10 4))
  (define (cuts ax ay bx by) (cuts-box? (point ax ay) (point bx by) box))
  (check-true (cuts -9 0 9 0))
  (check-true (cuts -9 0 -4 0))
  (check-true (cuts -1 0 1 0))
  (check-true (cuts 0 -9 0 9))
  (check-true (cuts 0 0 0 0))
  (check-true (cuts -9 -9 9 9))
  (check-false (cuts -9 2 9 2))
  (check-false (cuts -9 0 -5 0))
  (check-false (cuts 5 -9 5 9))
  (check-false (cuts 5 0 5 0))
  (check-false (cuts 6 0 9 0)))

(test-case "a picture in which a link runs over a third thing is refused"
  (check-exn #rx"runs over a thing"
             (lambda () (compose-scene in-a-line (straight in-a-line) (measure size size (lambda (_) #f))))))
