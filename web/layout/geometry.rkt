#lang racket/base
;; Points, boxes and convex hulls: the little geometry the layout and the drawings need. No contracts here: this runs in
;; the layout's inner loop, and the modules that use it have theirs at their own edge.
(require racket/list racket/math)
(struct point (x y) #:transparent)
;; A box by its middle, its width and its height.
(struct box-at (middle width height) #:transparent)
(provide (struct-out point) (struct-out box-at) corners hull mean distance overlap how-far-out edge-point clearest dots-around
         between wider-box in-box? bounds cuts-box? meeting)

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

  (cons (box-at-middle b)
        (for*/list ([(p q) (in-parallel at (append (cdr at) (list (car at))))] [share (in-list '(0 0.2 0.4 0.6 0.8))]) (between p q share))))

(define (between a b share)
  (point (+ (point-x a) (* share (- (point-x b) (point-x a)))) (+ (point-y a) (* share (- (point-y b) (point-y a))))))

(define (wider-box b by) (box-at (box-at-middle b) (+ (box-at-width b) (* 2 by)) (+ (box-at-height b) (* 2 by))))

(define (in-box? p b)
  (and (<= (abs (- (point-x p) (point-x (box-at-middle b)))) (/ (box-at-width b) 2))
       (<= (abs (- (point-y p) (point-y (box-at-middle b)))) (/ (box-at-height b) 2))))

;; The smallest box around some points, never quite flat.
(define (bounds points)
  (define-values (xs ys) (values (map point-x points) (map point-y points)))
  (define-values (left right top low) (values (apply min xs) (apply max xs) (apply min ys) (apply max ys)))
  (box-at (point (/ (+ left right) 2) (/ (+ top low) 2)) (+ 1 (- right left)) (+ 1 (- low top))))

;; Whether the piece from a to b goes through a box. A piece that runs across or down needs only comparisons, and lanes ask
;; this of hundreds of thousands of them.
(define (cuts-box? a b box)
  (define-values (ax ay bx by) (values (point-x a) (point-y a) (point-x b) (point-y b)))
  (define m (box-at-middle box))
  (define (through along-a along-b level middle long-half level-middle level-half)
    (and (< (- level-middle level-half) level (+ level-middle level-half))
         (< (max (min along-a along-b) (- middle long-half)) (min (max along-a along-b) (+ middle long-half)))))
  (define-values (half-wide half-high) (values (/ (box-at-width box) 2) (/ (box-at-height box) 2)))
  (cond
    [(and (= ay by) (not (= ax bx))) (through ax bx ay (point-x m) half-wide (point-y m) half-high)]
    [(and (= ax bx) (not (= ay by))) (through ay by ax (point-y m) half-high (point-x m) half-wide)]
    [else (slant-cuts-box? a b box)]))

;; Any other piece, and a mere point, by clipping it to the box's two bands.
(define (slant-cuts-box? a b box)
  (define m (box-at-middle box))
  (define (band from to middle half)
    (define d (- to from))
    (define-values (low high) (values (- middle half) (+ middle half)))
    (if (zero? d)
        (if (< low from high) (values 0.0 1.0) (values 1.0 0.0))
        (let ([s (/ (- low from) d)] [t (/ (- high from) d)]) (values (min s t) (max s t)))))
  (define-values (x0 x1) (band (point-x a) (point-x b) (point-x m) (/ (box-at-width box) 2)))
  (define-values (y0 y1) (band (point-y a) (point-y b) (point-y m) (/ (box-at-height box) 2)))
  (< (max x0 y0 0.0) (min x1 y1 1.0)))

;; Where two pieces meet, or #f: the crossing, or the middle of what they share when they lie on each other.
(define (meeting a b c d)
  (define-values (s1 s2 s3 s4) (values (turn a b c) (turn a b d) (turn c d a) (turn c d b)))
  (cond
    [(and (zero? s1) (zero? s2)) (shared-middle a b c d)]
    [(and (<= (* s1 s2) 0) (<= (* s3 s4) 0) (not (= s3 s4))) (between a b (/ s3 (- s3 s4)))]
    [else #f]))

(define (shared-middle a b c d)
  (define side (if (>= (abs (- (point-x b) (point-x a))) (abs (- (point-y b) (point-y a)))) point-x point-y))
  (define (sorted p q) (if (< (side p) (side q)) (cons p q) (cons q p)))
  (define-values (one other) (values (sorted a b) (sorted c d)))
  (define start (if (> (side (car one)) (side (car other))) (car one) (car other)))
  (define end (if (< (side (cdr one)) (side (cdr other))) (cdr one) (cdr other)))
  (and (> (- (side end) (side start)) 1) (between start end 1/2)))
