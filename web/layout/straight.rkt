#lang racket/base
;; Links as straight lines from middle to middle. Links between the same two things lie side by side.
(require racket/contract/base "../model/web.rkt" "geometry.rkt" "placed.rkt" "path.rkt")
(provide (contract-out [straight router/c]))

(define beside 9)

(define (straight p)
  (define relations (web-relations (placed-web p)))
  (define (between-same r other)
    (or (and (equal? (relation-from r) (relation-from other)) (equal? (relation-to r) (relation-to other)))
        (and (equal? (relation-from r) (relation-to other)) (equal? (relation-to r) (relation-from other)))))
  (for/list ([r (in-list relations)])
    (define same (for/list ([other (in-list relations)] #:when (between-same r other)) other))
    (define nth (for/first ([other (in-list same)] [i (in-naturals)] #:when (eq? other r)) i))
    (run r (line-between (box-of p (relation-from r)) (box-of p (relation-to r)) (string<? (relation-from r) (relation-to r))
                         (* beside (- nth (/ (sub1 (length same)) 2)))))))

;; aside: how far the line lies beside the one through both middles; the two directions count from the same side.
(define (line-between a b forward? aside)
  (define-values (m n) (values (box-at-middle a) (box-at-middle b)))
  (define long (max 1 (distance m n)))
  (define by (/ (if forward? aside (- aside)) long))
  (define (moved q) (point (+ (point-x q) (* by (- (point-y m) (point-y n)))) (+ (point-y q) (* by (- (point-x n) (point-x m))))))
  (bent (list (leaves a (moved m) (moved n)) (leaves b (moved n) (moved m)))))

;; Where a line that starts inside a box leaves it.
(define (leaves b inside towards)
  (define shifted (box-at inside (box-at-width b) (box-at-height b)))
  (define out (edge-point shifted towards))
  ;; the box itself is not quite around `inside`: walk back until the point is on it
  (let back ([share 1.0]) (define at (between inside out share)) (if (or (in-box? at b) (<= share 0)) at (back (- share 0.02)))))
