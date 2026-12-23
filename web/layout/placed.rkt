#lang racket/base
;; What every layout gives: where each thing stands, and which circles are to be drawn around them. And what makes it true: no
;; thing stands in a circle it does not lie in.
(require racket/contract/base racket/list "../model/web.rkt" "geometry.rkt")
(provide (contract-out
          [struct placed ([web web?] [boxes (hash/c string? box-at?)] [circles (listof cluster?)])]
          [size-of/c contract?]
          [cluster-room exact-positive-integer?]
          [box-of (-> placed? string? box-at?)]
          [circle-outline (-> placed? cluster? (listof point?))]
          [intruders (-> placed? (listof (cons/c string? string?)))]))

(define positive/c (and/c real? positive?))
;; How a layout learns how large a thing is.
(define size-of/c (-> thing? (cons/c positive/c positive/c)))

;; circles: clusters of the web, or parts of them, when the layout keeps their members together; none when it does not.
(struct placed (web boxes circles) #:transparent)
(define (box-of p id) (hash-ref (placed-boxes p) id))

;; The room a circle keeps around its things.
(define cluster-room 22)

;; The hull of a circle's boxes: what is drawn lies cluster-room further out.
(define (circle-outline p c) (hull (append-map (lambda (id) (corners (box-of p id))) (cluster-members c))))

;; Every thing any part of whose box stands in a circle it does not lie in, with that circle.
(define (intruders p)
  (for*/list ([c (in-list (placed-circles p))]
              [outline (in-value (circle-outline p c))]
              [(id b) (in-hash (placed-boxes p))]
              #:unless (member id (cluster-members c))
              #:when (ormap (lambda (dot) (< (how-far-out outline dot) cluster-room)) (dots-around b)))
    (cons id (cluster-id c))))
