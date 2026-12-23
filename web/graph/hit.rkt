#lang racket/base
;; The fewest things that hit every one of some sets: each set holds at least one of them. A set is a whole number, a bit for
;; each thing, as in numbered.rkt.
(require racket/contract/base racket/list "numbered.rkt")
(provide (contract-out
          [hit-all (-> (listof exact-positive-integer?) exact-nonnegative-integer? exact-nonnegative-integer?)]
          [hit-soon (-> (listof exact-positive-integer?) exact-nonnegative-integer?)]))

(define (meets? a b) (not (eqv? 0 (bitwise-and a b))))

;; Exactly the fewest. at-least: a number known to be needed, where the search begins.
(define (hit-all sets at-least)
  (define plain (needed sets))
  ;; for sets met before, the most things that were too few: the same question comes up on many ways
  (define too-few (make-hash))

  ;; One way to hit them all with at most so many, or #f. The smallest set must be hit by one of its things; once one of them
  ;; was tried in vain, it is out for the others too, so that no choice is looked at twice.
  (define (hit sets size)
    (cond
      [(null? sets) 0]
      [(eqv? 0 (car sets)) #f]
      [(or (<= size (hash-ref too-few sets -1)) (> (surely sets) size)) #f]
      [else
       (define found
         (let try ([left (car sets)] [sets sets])
           (and (not (eqv? 0 left))
                (let* ([one (most-wanted left sets)]
                       [rest (hit (needed (filter (lambda (s) (not (meets? s one))) sets)) (sub1 size))])
                  (if rest
                      (bitwise-ior one rest)
                      (try (without left one) (map (lambda (s) (without s one)) sets)))))))
       (unless found (hash-set! too-few sets size))
       found]))

  (let try ([size at-least]) (or (hit plain size) (try (add1 size)))))

;; The same question made smaller, the smallest set first: a set that holds another is hit with it, and a thing that hits
;; nothing but what some other thing hits too is never needed.
(define (needed sets)
  (define sorted (sort (remove-duplicates sets eqv?) < #:key how-many #:cache-keys? #t))
  (define kept
    (reverse
     (for/fold ([kept '()]) ([s (in-list sorted)])
       (if (ormap (lambda (k) (eqv? 0 (without k s))) kept) kept (cons s kept)))))
  (define hits
    (for/list ([i (in-list (set->list (apply bitwise-ior 0 kept)))])
      (cons (bit i) (for/fold ([in 0]) ([s (in-list kept)] [n (in-naturals)] #:when (in-set? i s)) (bitwise-ior in (bit n))))))
  (define idle
    (let look ([left hits] [stay '()] [idle 0])
      (cond
        [(null? left) idle]
        [(ormap (lambda (h) (eqv? 0 (without (cdar left) (cdr h)))) (append stay (cdr left))) (look (cdr left) stay (bitwise-ior idle (caar left)))]
        [else (look (cdr left) (cons (car left) stay) idle)])))
  (if (eqv? 0 idle) kept (needed (map (lambda (s) (without s idle)) kept))))

;; How many things are surely needed. Give each set a weight so that no thing hits more than 1 of weight in all: then so many
;; things are needed as the weights sum up to. Each set first gets its part of its busiest thing, then what room is left.
(define (surely sets)
  (define members (map set->list sets))
  (define busy (make-vector (integer-length (apply bitwise-ior sets)) 0))
  (for* ([m (in-list members)] [i (in-list m)]) (vector-set! busy i (add1 (vector-ref busy i))))
  (define room (make-vector (vector-length busy) 1.0))
  (define (give! m weight) (for ([i (in-list m)]) (vector-set! room i (- (vector-ref room i) weight))) weight)
  (define fair (for/fold ([sum 0.0]) ([m (in-list members)]) (+ sum (give! m (/ 1.0 (for/fold ([most 1]) ([i (in-list m)]) (max most (vector-ref busy i))))))))
  (define all (for/fold ([sum fair]) ([m (in-list members)]) (+ sum (give! m (max 0.0 (for/fold ([least 1.0]) ([i (in-list m)]) (min least (vector-ref room i))))))))
  ;; a hair less, so that rounding never makes it too many
  (max (apart sets) (inexact->exact (ceiling (- all 1e-6)))))

;; Sets that have nothing in common need one thing each.
(define (apart sets)
  (for/fold ([count 0] [used 0] #:result count) ([s (in-list sets)])
    (if (meets? s used) (values count used) (values (add1 count) (bitwise-ior used s)))))

(define (most-wanted set sets)
  (argmax (lambda (one) (count (lambda (s) (meets? s one)) sets)) (map bit (set->list set))))

;; A quick way that need not be the fewest: always the thing most sets still want.
(define (hit-soon sets)
  (if (null? sets)
      0
      (let ([one (most-wanted (apply bitwise-ior sets) sets)])
        (bitwise-ior one (hit-soon (filter (lambda (s) (not (meets? s one))) sets))))))
