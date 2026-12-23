#lang racket/base
;; Links as curves: each swings out as little as it can without running over a third thing, and two links between the same
;; things swing out differently.
(require racket/contract/base racket/list "../model/web.rkt" "geometry.rkt" "placed.rkt" "path.rkt")
(provide (contract-out [curved router/c]))

;; How far a curve swings out, as a share of its length, to one side or the other.
(define bends '(0.10 -0.10 0.24 -0.24 0.38 -0.38 0.54 -0.54 0.72 -0.72 0.95 -0.95))

(define (curved p)
  (for/fold ([done '()] [used (hash)] #:result (reverse done)) ([r (in-list (web-relations (placed-web p)))])
    (define ends (sort (list (relation-from r) (relation-to r)) string<?))
    (define free (remove* (hash-ref used ends '()) bends))
    (define choices (if (null? free) bends free))
    (define best (argmin (lambda (bend) (length (run-over p (run r (swung p r bend))))) choices))
    (values (cons (run r (swung p r best)) done) (hash-update used ends (lambda (others) (cons best others)) '()))))

(define (swung p r share)
  (define-values (a b) (values (box-of p (relation-from r)) (box-of p (relation-to r))))
  (define-values (m n) (values (box-at-middle a) (box-at-middle b)))
  (define side (if (string<? (relation-from r) (relation-to r)) share (- share)))
  (define bend
    (point (+ (/ (+ (point-x m) (point-x n)) 2) (* side (- (point-y m) (point-y n))))
           (+ (/ (+ (point-y m) (point-y n)) 2) (* side (- (point-x n) (point-x m))))))
  (curve (edge-point a bend) bend (edge-point b bend)))
