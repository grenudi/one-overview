#lang racket/base
;; The way a link takes across a picture, and the two things that can be wrong with it: it runs over a thing it does not
;; concern, which then seems to be what it is about, or it crosses other links.
(require racket/contract/base racket/list "../model/web.rkt" "geometry.rkt" "placed.rkt")
(provide (contract-out
          [struct curve ([from point?] [bend point?] [to point?])]
          [struct bent ([points (listof point?)])]
          [struct run ([relation relation?] [path path?])]
          [path? (-> any/c boolean?)]
          [router/c contract?]
          [along (-> path? (real-in 0 1) point?)]
          [path-dots (-> path? (listof point?))]
          [run-over (-> placed? run? (listof string?))]
          [misleading (-> placed? (listof run?) (listof (cons/c relation? string?)))]
          [crossings (-> placed? (listof run?) exact-nonnegative-integer?)]))

;; A curve drawn towards bend, or straight pieces through every point.
(struct curve (from bend to) #:transparent)
(struct bent (points) #:transparent)
(define (path? v) (or (curve? v) (bent? v)))
(struct run (relation path) #:transparent)
;; Every way of running links is one of these: a layout in, a run for each relation out, in the relations' order.
(define router/c (-> placed? (listof run?)))

;; The point a share of the way along.
(define (along p t)
  (cond
    [(curve? p)
     (define (at side)
       (+ (* (- 1 t) (- 1 t) (side (curve-from p))) (* 2 t (- 1 t) (side (curve-bend p))) (* t t (side (curve-to p)))))
     (point (at point-x) (at point-y))]
    [else
     (define points (bent-points p))
     (define total (for/sum ([a (in-list points)] [b (in-list (cdr points))]) (distance a b)))
     (let walk ([points points] [left (* t total)])
       (define-values (a b) (values (car points) (cadr points)))
       (define piece (distance a b))
       (if (and (> left piece) (pair? (cddr points)))
           (walk (cdr points) (- left piece))
           (between a b (if (zero? piece) 0 (min 1 (/ left piece))))))]))

(define pieces 24)
(define (path-dots p)
  (if (curve? p) (for/list ([i (in-range (add1 pieces))]) (along p (/ (exact->inexact i) pieces))) (bent-points p)))

(define (run-over p r)
  (define own (list (relation-from (run-relation r)) (relation-to (run-relation r))))
  (define dots (path-dots (run-path r)))
  (for/list ([(id box) (in-hash (placed-boxes p))]
             #:unless (member id own)
             #:when (for/or ([a (in-list dots)] [b (in-list (cdr dots))]) (cuts-box? a b box)))
    id))

(define (misleading p runs)
  (for*/list ([r (in-list runs)] [id (in-list (run-over p r))]) (cons (run-relation r) id)))

;; How often two links cross, or lie on each other. Where both begin or end at one thing they must meet, and that is not
;; counted.
(define near-its-end 16)
(define (crossings p runs)
  (define drawn (for/list ([r (in-list runs)]) (define dots (path-dots (run-path r))) (list r dots (bounds dots))))
  (let count ([left drawn] [sum 0])
    (if (null? left)
        sum
        (count (cdr left) (+ sum (for/sum ([other (in-list (cdr left))]) (crossed p (car left) other)))))))

(define (crossed p one other)
  (cond
    [(not (positive? (overlap (third one) (third other)))) 0]
    [else
     (define (ends r) (list (relation-from (run-relation r)) (relation-to (run-relation r))))
     (define shared (filter (lambda (id) (member id (ends (first other)))) (ends (first one))))
     (define at-ends (for/list ([id (in-list shared)]) (wider-box (box-of p id) near-its-end)))
     (for*/sum ([(a b) (in-parallel (second one) (cdr (second one)))] [(c d) (in-parallel (second other) (cdr (second other)))])
       (define at (meeting a b c d))
       (if (and at (not (ormap (lambda (box) (in-box? at box)) at-ends))) 1 0))]))
