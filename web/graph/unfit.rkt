#lang racket/base
;; The fewest links to leave out so that the rest can be drawn flat, exactly. This is hard for large graphs (NP-hard).
;; Kuratowski proved that what cannot be drawn flat holds a knot: five nodes each tied to each, or three each tied to the same
;; three, by links or by ways of several. So every knot must lose a link. We gather knots, find the fewest links that hit each
;; of them, and look whether the rest is flat; if not, it shows knots that were missed. The number found is not too large, for
;; the knots alone need that many, nor too small, for the rest is flat.
(require racket/contract/base racket/list "links.rkt" "blocks.rkt" "faces.rkt" "hit.rkt" "numbered.rkt")
(provide (contract-out
          [knot (-> (listof link/c) (or/c #f (listof link/c)))]
          [unfit (-> (listof link/c) (listof link/c))]))

(define (unfit links) (append-map fewest (blocks links)))

;; A part that is not flat, but is without any one of its links; #f when all is flat. Links go in handfuls while the rest
;; stays tangled, and a handful that may not go is tried again in halves.
(define (knot links)
  (and (not (flat? links))
       (let thin ([kept links] [handful links])
         (define without (remove* handful kept))
         (cond
           [(not (flat? without)) without]
           [(null? (cdr handful)) kept]
           [else
            (define-values (one other) (split-at handful (quotient (length handful) 2)))
            (thin (thin kept one) other)]))))

;; The links of a block to leave out. A quick choice shows most of the knots still missed; only when it leaves the rest flat is
;; the fewest worked out.
(define (fewest links)
  (define place (for/hash ([l (in-list links)] [i (in-naturals)]) (values l i)))
  (define by-place (list->vector links))
  (define (as-set k) (for/fold ([set 0]) ([l (in-list k)]) (bitwise-ior set (bit (hash-ref place l)))))
  (define (rest-after set) (remove* (map (lambda (i) (vector-ref by-place i)) (set->list set)) links))
  (define in-some-order (shuffler))
  (define (knots-in links times) (if (flat? links) '() (remove-duplicates (for/list ([_ (in-range times)]) (as-set (knot (in-some-order links)))) eqv?)))
  (define first-knots (sort (knots-in links (* 20 (length links))) < #:key how-many))
  (let again ([knots (take first-knots (min (* 4 (length links)) (length first-knots)))] [at-least 0])
    (define (missed out) (knots-in (rest-after out) 12))
    (define soon (missed (hit-soon knots)))
    (cond
      [(pair? soon) (again (append soon knots) at-least)]
      [else
       (define out (hit-all knots at-least))
       (define more (missed out))
       (if (null? more) (map (lambda (i) (vector-ref by-place i)) (set->list out)) (again (append more knots) (how-many out)))])))

;; Another order of the links shows another knot, and short knots, of which many are tried, settle most. The orders are drawn by
;; lot, but by the same lot every time, so that the same links always give the same answer.
(define (shuffler)
  (define lot (vector->pseudo-random-generator (vector 1 2 3 4 5 6)))
  (lambda (links) (parameterize ([current-pseudo-random-generator lot]) (shuffle links))))
