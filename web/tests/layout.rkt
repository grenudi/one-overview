#lang racket/base
;; The layout tells no untruth: no box on another, nothing inside a cluster it does not lie in, and the same web twice is
;; the same picture.
(require rackunit racket/list "../model/web.rkt" "../layout/geometry.rkt" "../layout/spring.rkt"
         (except-in "../layout/scene.rkt" cluster-room) "samples.rkt")

(define (size _) (cons 80 30))
(define placed-small (lay-out small size))
(define boxes (hash-values (placed-boxes placed-small)))

(check-equal? (hash-count (placed-boxes placed-small)) (length things))
(check-equal? (intruders placed-small) '())
(for ([pair (in-combinations boxes 2)]) (check-equal? (overlap (first pair) (second pair)) 0))
(check-equal? (placed-boxes (lay-out small size)) (placed-boxes placed-small))
(check-equal? (hash-count (placed-boxes (lay-out (make-web '() '() '() '()) size))) 0)

(test-case "an intruder is seen"
  (define at (hash-ref (placed-boxes placed-small) "saw"))
  (define moved (placed small (hash-set (placed-boxes placed-small) "notes" at)))
  (check-not-false (member '("notes" . "tools") (intruders moved))))

(test-case "every link is routed, and speaks only when it has words"
  (define (words r) (and (equal? (tie-kind (car (relation-ties r))) "runs") (cons 30 12)))
  (define s (compose-scene small (measure size size words) 'near))
  (check-equal? (length (scene-routes s)) (length relations))
  (check-equal? (map (lambda (r) (tie-kind (car (relation-ties (route-relation r))))) (filter route-words (scene-routes s))) '("runs")))

(test-case "geometry"
  (define square (list (point 0 0) (point 10 0) (point 10 10) (point 0 10)))
  (check-equal? (length (hull (cons (point 5 5) square))) 4)
  (check-true (< (how-far-out (hull square) (point 5 5)) 0))
  (check-equal? (how-far-out (hull square) (point 14 5)) 4.0)
  (check-equal? (edge-point (box-at (point 0 0) 10 4) (point 100 0)) (point 5.0 0))
  (check-equal? (overlap (box-at (point 0 0) 10 10) (box-at (point 5 0) 10 10)) 50))

(test-case "a link bends around a thing that stands between its ends"
  (define w (make-web kinds (map (lambda (id) (thing id id "" "" "" "" #f "")) (list "a" "b" "between"))
                      (list (relation "a" "b" (list (tie "runs" 1)))) '()))
  (define line (placed w (hash "a" (box-at (point 0 0) 40 20) "between" (box-at (point 0 100) 60 20) "b" (box-at (point 0 200) 40 20))))
  (check-equal? (misleading (place-words line (measure size size (lambda (_) #f)))) '()))

(test-case "a picture in which a circle holds a stranger is refused, were it only by a box's edge"
  (define two (make-web '() (map (lambda (id) (thing id id "" "" "" "" #f "")) '("in" "out")) '() (list (cluster "c" "C" "" '("in") '("in")))))
  (define (with-out-at x) (placed two (hash "in" (box-at (point 0 0) 40 20) "out" (box-at (point x 0) 200 20))))
  (define no-words (measure size size (lambda (_) #f)))
  (check-equal? (intruders (with-out-at 150)) '())
  (check-equal? (intruders (with-out-at 130)) '(("out" . "c")))
  (check-exn #rx"stands in a circle" (lambda () (place-words (with-out-at 130) no-words))))
