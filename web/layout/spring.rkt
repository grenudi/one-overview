#lang racket/base
;; Where each thing of a web stands. A spring layout in which the clusters come first: things that are related pull each
;; other, all things push each other away, the members of a cluster gather, and a thing is pushed out of every cluster it
;; does not lie in. It starts from fixed places and uses no chance, so the same web always gives the same picture; of a few
;; such starts the one that comes out best is kept.
(require racket/contract/base racket/flonum racket/list racket/math "../model/web.rkt" "geometry.rkt")
(provide (contract-out
          [struct placed ([web web?] [boxes (hash/c string? box-at?)])]
          [cluster-room exact-positive-integer?]
          [cluster-outline (-> placed? cluster? (listof point?))]
          [intruders (-> placed? (listof (cons/c string? string?)))]
          [lay-out (->* (web? (-> thing? (cons/c positive/c positive/c))) (#:shape positive/c #:apart positive/c) placed?)]))

(define positive/c (and/c real? positive?))
(struct placed (web boxes) #:transparent)

;; The room a cluster keeps around its things, and a thing keeps to another.
(define cluster-room 22)
(define gap 16.0)
(define outside (+ cluster-room 10))
(define starts 4)
(define steps 260)
(define settling 160)
(define parting 60)

;; The hull of a cluster's boxes: what is drawn lies cluster-room further out.
(define (cluster-outline p c)
  (hull (append-map (lambda (id) (corners (hash-ref (placed-boxes p) id))) (cluster-members c))))

;; Every thing any part of whose box stands in a cluster it does not lie in, with that cluster: a picture that says something
;; untrue.
(define (intruders p)
  (for*/list ([c (in-list (web-clusters (placed-web p)))]
              [outline (in-value (cluster-outline p c))]
              [(id b) (in-hash (placed-boxes p))]
              #:unless (member id (cluster-members c))
              #:when (ormap (lambda (dot) (< (how-far-out outline dot) cluster-room)) (dots-around b)))
    (cons id (cluster-id c))))

;; size-of: a thing's width and height. shape: how much wider than high the whole should be. apart: how far related things
;; keep from each other, more where every link is to say something.
(define (lay-out w size-of #:shape [shape 1.4] #:apart [apart 95])
  (define tries (for/list ([start (in-range (if (null? (web-clusters w)) 1 starts))]) (one-try w size-of shape apart start)))
  (argmin (lambda (p) (+ (* 100000 (length (intruders p))) (total-link-length p))) tries))

(define (total-link-length p)
  (define (middle id) (box-at-middle (hash-ref (placed-boxes p) id)))
  (for/sum ([r (in-list (web-relations (placed-web p)))])
    (distance (middle (relation-from r)) (middle (relation-to r)))))

;; Where the things stand while the layout works, and how large they are: flat vectors of flonums, for this is the inner loop.
(struct field (n xs ys half-widths half-heights))
(define-syntax-rule (add! v i d) (flvector-set! v i (fl+ (flvector-ref v i) d)))
(define (move! f i dx dy)
  (add! (field-xs f) i dx)
  (add! (field-ys f) i dy))

(define (one-try w size-of shape apart start)
  (define things (web-things w))
  (define n (length things))
  (define index (for/hash ([t (in-list things)] [i (in-naturals)]) (values (thing-id t) i)))
  (define sizes (map size-of things))
  (define (halves side) (for/flvector #:length n ([s (in-list sizes)]) (/ (exact->inexact (side s)) 2.0)))
  (define groups
    (for/list ([c (in-list (web-clusters w))]) (map (lambda (id) (hash-ref index id)) (cluster-members c))))
  (define springs (springs-of w index n))
  (define-values (xs ys) (starting-places groups n (* 1.1 apart (sqrt n)) shape start))
  (define f (field n xs ys (halves car) (halves cdr)))
  (define near (exact->inexact apart))
  (define wide (exact->inexact shape))
  (for ([step (in-range (+ steps settling parting))])
    (when (< step (+ steps settling))
      (define heat (max 2.0 (* 40.0 (- 1.0 (/ (exact->inexact step) steps)))))
      (define-values (fx fy) (values (make-flvector n) (make-flvector n)))
      (push-apart f wide near fx fy)
      (pull-related f springs wide near fx fy)
      (gather f groups wide fx fy)
      (step-by f fx fy wide heat))
    (when (and (> step (quotient steps 4)) (or (> step steps) (even? step))) (keep-out! f groups))
    (when (> step steps) (part! f)))
  (placed w (for/hash ([t (in-list things)] [size (in-list sizes)] [i (in-naturals)])
              (values (thing-id t) (box-at (point (exact-round (flvector-ref xs i)) (exact-round (flvector-ref ys i))) (car size) (cdr size))))))

;; Each related pair once, pulled less the more relations its busier end has: a library everybody uses must not draw
;; everybody to itself.
(struct spring (a b strength))
(define (springs-of w index n)
  (define pairs
    (remove-duplicates
     (for/list ([r (in-list (web-relations w))])
       (define a (hash-ref index (relation-from r)))
       (define b (hash-ref index (relation-to r)))
       (cons (min a b) (max a b)))))
  (define ties (make-vector n 0))
  (for* ([p (in-list pairs)] [i (in-list (list (car p) (cdr p)))]) (vector-set! ties i (add1 (vector-ref ties i))))
  (for/list ([p (in-list pairs)])
    (spring (car p) (cdr p) (/ 1.0 (sqrt (exact->inexact (max (vector-ref ties (car p)) (vector-ref ties (cdr p)))))))))

;; The clusters stand in a ring, in another order for each start; their things in a spiral around the middle of the
;; clusters they lie in.
(define (starting-places groups n spread shape start)
  (define count (max 1 (length groups)))
  (define stride (list-ref (filter (lambda (s) (= 1 (gcd s count))) (range 1 (+ count starts 20))) start))
  (define middles
    (for/list ([_ (in-list groups)] [k (in-naturals)])
      (define turn (/ (* 2 pi (modulo (* k stride) count)) count))
      (cons (* spread 0.5 shape (cos turn)) (* spread 0.5 (sin turn)))))
  (define-values (xs ys) (values (make-flvector n) (make-flvector n)))
  (for ([i (in-range n)])
    (define mine (for/list ([g (in-list groups)] [m (in-list middles)] #:when (memv i g)) m))
    (define golden (* (+ i start) 2.399963))
    (define away (* 14.0 (sqrt (add1 i))))
    (define (middle side) (if (null? mine) 0.0 (/ (apply + (map side mine)) (length mine))))
    (flvector-set! xs i (exact->inexact (+ (middle car) (* away (cos golden)))))
    (flvector-set! ys i (exact->inexact (+ (middle cdr) (* away (sin golden))))))
  (values xs ys))

;; The forces of one step, each added to fx and fy. Distances are measured as if the picture were as wide as it is high.
(define-syntax-rule (between f wide a b)
  (let* ([dx (fl/ (fl- (flvector-ref (field-xs f) a) (flvector-ref (field-xs f) b)) wide)]
         [dy (fl- (flvector-ref (field-ys f) a) (flvector-ref (field-ys f) b))])
    (values dx dy (flmax 1.0 (flsqrt (fl+ (fl* dx dx) (fl* dy dy)))))))

(define-syntax-rule (both-ways fx fy a b dx dy by)
  (let ([x (fl* dx by)] [y (fl* dy by)])
    (add! fx a x)
    (add! fy a y)
    (add! fx b (fl- 0.0 x))
    (add! fy b (fl- 0.0 y))))

(define (push-apart f wide near fx fy)
  (define n (field-n f))
  (for* ([a (in-range n)] [b (in-range (add1 a) n)])
    (define-values (dx dy d) (between f wide a b))
    (both-ways fx fy a b dx dy (fl/ (fl* near near) (fl* d d)))))

(define (pull-related f springs wide near fx fy)
  (for ([s (in-list springs)])
    (define-values (dx dy d) (between f wide (spring-a s) (spring-b s)))
    (both-ways fx fy (spring-a s) (spring-b s) dx dy (fl- 0.0 (fl* (spring-strength s) (fl/ d near))))))

;; A cluster's things are drawn to its middle, and all things a little to the middle of the picture.
(define (gather f groups wide fx fy)
  (define-values (xs ys) (values (field-xs f) (field-ys f)))
  (define (drawn i to-x to-y by)
    (add! fx i (fl* by (fl/ (fl- to-x (flvector-ref xs i)) wide)))
    (add! fy i (fl* by (fl- to-y (flvector-ref ys i)))))
  (for ([g (in-list groups)])
    (define (middle side) (/ (for/fold ([sum 0.0]) ([i (in-list g)]) (fl+ sum (flvector-ref side i))) (length g)))
    (define-values (mx my) (values (middle xs) (middle ys)))
    (for ([i (in-list g)]) (drawn i mx my 1.2)))
  (for ([i (in-range (field-n f))]) (drawn i 0.0 0.0 0.3)))

;; Every thing goes where its forces take it, no further than the heat allows.
(define (step-by f fx fy wide heat)
  (for ([i (in-range (field-n f))])
    (define-values (x y) (values (flvector-ref fx i) (flvector-ref fy i)))
    (define force (flmax 1.0 (flsqrt (fl+ (fl* x x) (fl* y y)))))
    (define reach (fl/ (flmin heat (fl* 0.2 force)) force))
    (move! f i (fl* wide (fl* x reach)) (fl* y reach))))

(define (middle-of f i) (point (flvector-ref (field-xs f) i) (flvector-ref (field-ys f) i)))
(define (corners-of f i)
  (corners (box-at (middle-of f i) (* 2.0 (flvector-ref (field-half-widths f) i)) (* 2.0 (flvector-ref (field-half-heights f) i)))))

;; A thing in the way of a cluster it does not lie in steps out of it.
(define (keep-out! f groups)
  (for ([g (in-list groups)])
    (define outline (hull (append-map (lambda (i) (corners-of f i)) g)))
    (define middle (mean (map (lambda (i) (middle-of f i)) g)))
    (for ([i (in-range (field-n f))] #:unless (memv i g))
      (define at (middle-of f i))
      (define nearest (for/fold ([least +inf.0]) ([corner (in-list (cons at (corners-of f i)))]) (min least (how-far-out outline corner))))
      (define short (min 24.0 (- outside nearest)))
      (when (positive? short)
        (define d (max 1.0 (distance at middle)))
        (move! f i (* short (/ (- (point-x at) (point-x middle)) d)) (* short (/ (- (point-y at) (point-y middle)) d)))))))

;; Two boxes that touch part along the shorter way.
(define (part! f)
  (define (over side halves a b)
    (fl- (fl+ gap (fl+ (flvector-ref halves a) (flvector-ref halves b))) (flabs (fl- (flvector-ref side a) (flvector-ref side b)))))
  (define (half by side a b) (if (fl< (flvector-ref side a) (flvector-ref side b)) (fl* -0.5 by) (fl* 0.5 by)))
  (for* ([a (in-range (field-n f))] [b (in-range (add1 a) (field-n f))])
    (define over-x (over (field-xs f) (field-half-widths f) a b))
    (define over-y (over (field-ys f) (field-half-heights f) a b))
    (when (and (fl> over-x 0.0) (fl> over-y 0.0))
      (define-values (x y)
        (if (fl< over-x over-y) (values (half over-x (field-xs f) a b) 0.0) (values 0.0 (half over-y (field-ys f) a b))))
      (move! f a x y)
      (move! f b (fl- 0.0 x) (fl- 0.0 y)))))
