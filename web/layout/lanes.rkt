#lang racket/base
;; Links in lanes: only across and down, turning at right angles in the free room between the boxes. For each link the ways
;; with one, two or four turns are tried, shortest first, and of the first that touch no box the one is taken that lies on
;; and crosses the fewest links already there. It counts in flonums: in exact fractions the same search over a web of fifty
;; things took a minute.
(require racket/contract/base racket/list "../model/web.rkt" "geometry.rkt" "placed.rkt" "path.rkt")
(provide (contract-out [lanes router/c]))

(define clear 9)        ; how far a lane keeps from a box
(define lane-width 7)   ; how far two lanes keep from each other
(define turn-cost 40)
(define weighed 40)     ; how many free ways are weighed against the links already there

(define (lanes placed-exactly)
  (define p (in-flonums placed-exactly))
  (define boxes (placed-boxes p))
  (define relations (web-relations (placed-web p)))
  (define port (ports p relations))
  (define-values (across down) (free-lines (hash-values boxes)))
  (for/fold ([done '()] #:result (reverse done)) ([r (in-list relations)])
    (define-values (from to) (values (relation-from r) (relation-to r)))
    (define ways (ways-between (box-of p from) (box-of p to) (hash-ref port (cons from r)) (hash-ref port (cons to r)) across down))
    (define others (for/list ([(id box) (in-hash boxes)] #:unless (member id (list from to))) (wider-box box clear)))
    (define ends (list (wider-box (box-of p from) -1) (wider-box (box-of p to) -1)))
    (define free (first-free (sort ways < #:key cost #:cache-keys? #t) (append ends others)))
    (define best (if (null? free) (car ways) (argmin (lambda (way) (+ (cost way) (trouble way done))) free)))
    (cons (run r (bent best)) done)))

(define (in-flonums p)
  (define (flo v) (exact->inexact v))
  (struct-copy placed p
               [boxes (for/hash ([(id b) (in-hash (placed-boxes p))])
                        (define m (box-at-middle b))
                        (values id (box-at (point (flo (point-x m)) (flo (point-y m))) (flo (box-at-width b)) (flo (box-at-height b)))))]))

;; Where each link meets each of its boxes: spread along the box's sides in the order of where the other ends are, so that
;; links do not have to cross to get there.
(define (ports p relations)
  (define (middle id) (box-at-middle (box-of p id)))
  (for*/hash ([t (in-list (web-things (placed-web p)))]
              [id (in-value (thing-id t))]
              [mine (in-value (filter (lambda (r) (member id (list (relation-from r) (relation-to r)))) relations))]
              [r (in-list mine)])
    (define (other r) (middle (if (equal? id (relation-from r)) (relation-to r) (relation-from r))))
    (define (spread side room)
      (define nth (index-of (sort mine < #:key (lambda (r) (side (other r)))) r eq?))
      (* (- nth (/ (sub1 (length mine)) 2)) (min 9 (/ (* 2 room) (length mine)))))
    (define-values (w h) (values (/ (box-at-width (box-of p id)) 2) (/ (box-at-height (box-of p id)) 2)))
    (values (cons id r) (point (+ (point-x (middle id)) (spread point-x (- w 6))) (+ (point-y (middle id)) (spread point-y (- h 4)))))))

;; The heights and widths at which a lane can run: beside each box, and a few more lanes next to that.
(define (free-lines boxes)
  (define (beside middle extent)
    (sort (remove-duplicates
           (for*/list ([b (in-list boxes)] [side (in-list '(-1 1))] [lane (in-range 5)])
             (+ (middle (box-at-middle b)) (* side (+ (/ (extent b) 2) clear 3 (* lane lane-width))))))
          <))
  (values (beside point-y box-at-height) (beside point-x box-at-width)))

;; Each way is its corners, from one box's port to the other's.
(define (ways-between a b port-a port-b across down)
  (define-values (ax ay bx by) (values (point-x port-a) (point-y port-a) (point-x port-b) (point-y port-b)))
  (define-values (aw ah bw bh) (values (/ (box-at-width a) 2) (/ (box-at-height a) 2) (/ (box-at-width b) 2) (/ (box-at-height b) 2)))
  (define (side middle half towards) (if (< towards middle) (- middle half) (+ middle half)))
  (define-values (am bm) (values (box-at-middle a) (box-at-middle b)))
  (define (left-or-right m half x) (side (point-x m) half x))
  (define (above-or-below m half y) (side (point-y m) half y))
  (define by-one-turn
    (list (list (point (left-or-right am aw bx) ay) (point bx ay) (point bx (above-or-below bm bh ay)))
          (list (point ax (above-or-below am ah by)) (point ax by) (point (left-or-right bm bw ax) by))))
  (define by-two-turns
    (append
     (for/list ([x (in-list down)])
       (list (point (left-or-right am aw x) ay) (point x ay) (point x by) (point (left-or-right bm bw x) by)))
     (for/list ([y (in-list across)])
       (list (point ax (above-or-below am ah y)) (point ax y) (point bx y) (point bx (above-or-below bm bh y))))))
  (define by-four-turns
    (for*/list ([ya (in-list (close-to am ah))] [yb (in-list (close-to bm bh))] [x (in-list down)])
      (list (point ax (above-or-below am ah ya)) (point ax ya) (point x ya) (point x yb) (point bx yb) (point bx (above-or-below bm bh yb)))))
  (append by-one-turn by-two-turns by-four-turns))

(define (close-to m half) (for*/list ([side (in-list '(-1 1))] [lane (in-range 4)]) (+ (point-y m) (* side (+ half clear 3 (* lane lane-width))))))

(define (cost way)
  (+ (for/sum ([a (in-list way)] [b (in-list (cdr way))]) (distance a b)) (* turn-cost (- (length way) 2))))

(define (first-free ways boxes)
  (let find ([ways ways] [found '()] [left weighed])
    (cond [(or (null? ways) (zero? left)) (reverse found)]
          [(touches? (car ways) boxes) (find (cdr ways) found left)]
          [else (find (cdr ways) (cons (car ways) found) (sub1 left))])))

(define (touches? way boxes)
  (for*/or ([(a b) (in-parallel way (cdr way))] [box (in-list boxes)]) (cuts-box? a b box)))

;; What a way costs among the links already there: much where it lies on one, some where it crosses one.
(define (trouble way done)
  (for*/sum ([r (in-list done)]
             [other (in-value (bent-points (run-path r)))]
             [(a b) (in-parallel way (cdr way))]
             [(c d) (in-parallel other (cdr other))])
    (cond [(lies-along? a b c d) 200] [(meeting a b c d) 60] [else 0])))

;; Whether two pieces run the same way, closer to each other than two lanes, side by side for some length.
(define (lies-along? a b c d)
  (define (along? one other)
    (and (= (other a) (other b)) (= (other c) (other d))
         (< (abs (- (other a) (other c))) (- lane-width 1))
         (> (- (min (max (one a) (one b)) (max (one c) (one d))) (max (min (one a) (one b)) (min (one c) (one d)))) 6)))
  (or (along? point-x point-y) (along? point-y point-x)))
