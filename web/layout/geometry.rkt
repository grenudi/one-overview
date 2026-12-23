#lang racket/base
;; Points, boxes and convex hulls: the little geometry the layout and the drawings need. No contracts here: this runs in
;; the layout's inner loop, and the modules that use it have theirs at their own edge.
(require racket/list racket/math)
(struct point (x y) #:transparent)
;; A box by its middle, its width and its height.
(struct box-at (middle width height) #:transparent)
(provide (struct-out point) (struct-out box-at) corners hull mean distance overlap how-far-out edge-point clearest dots-around)

(define (corners b)
  (define x (point-x (box-at-middle b)))
  (define y (point-y (box-at-middle b)))
  (define w (/ (box-at-width b) 2))
  (define h (/ (box-at-height b) 2))
  (list (point (- x w) (- y h)) (point (+ x w) (- y h)) (point (+ x w) (+ y h)) (point (- x w) (+ y h))))

(define (mean points)
  (define n (length points))
  (point (/ (apply + (map point-x points)) n) (/ (apply + (map point-y points)) n)))

;; > 0 when a, b, c turn left
(define (turn a b c)
  (- (* (- (point-x b) (point-x a)) (- (point-y c) (point-y a)))
     (* (- (point-y b) (point-y a)) (- (point-x c) (point-x a)))))

;; The convex hull, by Andrew's monotone chain, turning left from the leftmost point.
(define (hull points)
  (define sorted
    (sort (remove-duplicates points)
          (lambda (a b) (or (< (point-x a) (point-x b)) (and (= (point-x a) (point-x b)) (< (point-y a) (point-y b)))))))
  (define (chain points)
    (for/fold ([kept '()]) ([p (in-list points)])
      (let loop ([kept kept])
        (if (and (pair? kept) (pair? (cdr kept)) (<= (turn (cadr kept) (car kept) p) 0))
            (loop (cdr kept))
            (cons p kept)))))
  (if (< (length sorted) 3)
      sorted
      (append (reverse (cdr (chain sorted))) (reverse (cdr (chain (reverse sorted)))))))

;; How far a point lies outside a hull of at least three corners; negative inside it. Beyond a corner it says a little
;; less than the true distance, never more.
(define (how-far-out points p)
  (for/fold ([far -inf.0]) ([a (in-list points)] [b (in-list (append (cdr points) (list (car points))))])
    (define side (sqrt (+ (sqr (- (point-x b) (point-x a))) (sqr (- (point-y b) (point-y a))))))
    (if (zero? side) far (max far (- (/ (turn a b p) side))))))

;; Where the line from a box's middle towards a point leaves the box.
(define (edge-point b towards)
  (define m (box-at-middle b))
  (define dx (- (point-x towards) (point-x m)))
  (define dy (- (point-y towards) (point-y m)))
  (define (reach side d) (if (zero? d) +inf.0 (/ side 2 (abs d))))
  (define share (min (reach (box-at-width b) dx) (reach (box-at-height b) dy)))
  (if (>= share 1) towards (point (+ (point-x m) (* share dx)) (+ (point-y m) (* share dy)))))

(define (distance a b) (sqrt (+ (sqr (- (point-x a) (point-x b))) (sqr (- (point-y a) (point-y b))))))

;; The area two boxes share.
(define (overlap p q)
  (define (shared side extent)
    (max 0 (- (/ (+ (extent p) (extent q)) 2) (abs (- (side (box-at-middle p)) (side (box-at-middle q)))))))
  (* (shared point-x box-at-width) (shared point-y box-at-height)))

;; Of the places for some words, the one that covers least of what is already there; the first of equals.
(define (clearest places taken) (argmin (lambda (b) (for/sum ([t (in-list taken)]) (overlap b t))) places))

;; A box's middle, corners and points along its sides, close enough together that nothing of a cluster's size slips between.
(define (dots-around b)
  (define at (corners b))
  (define (between p q share) (point (+ (point-x p) (* share (- (point-x q) (point-x p)))) (+ (point-y p) (* share (- (point-y q) (point-y p))))))
  (cons (box-at-middle b)
        (for*/list ([(p q) (in-parallel at (append (cdr at) (list (car at))))] [share (in-list '(0 0.2 0.4 0.6 0.8))]) (between p q share))))
