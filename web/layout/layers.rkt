#lang racket/base
;; Layers: each thing stands above what it uses, as far as the relations allow, and near it. No circles are drawn, for a
;; layer holds things of many groups.
(require racket/contract/base racket/list racket/math
         "../model/web.rkt" "geometry.rkt" "placed.rkt" "ranks.rkt" "untangled.rkt")
(provide (contract-out [layers (-> web? size-of/c placed?)]))

(define beside 34)
(define below 96)
(define widest 1500)

(define (layers w size-of)
  (define size (for/hash ([t (in-list (web-things w))]) (values (thing-id t) (size-of t))))
  (define (width id) (car (hash-ref size id)))
  (define (place rows)
    (placed w
            (for*/hash ([(row i) (in-parallel rows (in-naturals))] [(id middle) (in-dict-pairs (middles-in row width))])
              (values id (box-at (point (exact-round middle) (* below i)) (width id) (cdr (hash-ref size id)))))
            '()))
  (untangled w (append-map (lambda (ids) (split-to-fit ids width)) (by-rank w)) place
             (lambda (p id) (point-x (box-at-middle (box-of p id))))))

(define (in-dict-pairs pairs) (in-parallel (map car pairs) (map cdr pairs)))

;; The things of each rank, those of one group beside each other at first.
(define (by-rank w)
  (define rank (ranks w))
  (define grouped (remove-duplicates (append (append-map cluster-own (web-clusters w)) (map thing-id (web-things w)))))
  (for/list ([r (in-range (add1 (apply max 0 (hash-values rank))))])
    (filter (lambda (id) (= r (hash-ref rank id))) grouped)))

;; A rank too wide for the picture stands in several rows of about one length.
(define (split-to-fit ids width)
  (define wide (for/sum ([id (in-list ids)]) (+ beside (width id))))
  (define per-row (max 1 (ceiling (/ (length ids) (max 1 (ceiling (/ wide widest)))))))
  (let split ([ids ids])
    (if (<= (length ids) per-row) (list ids) (cons (take ids per-row) (split (drop ids per-row))))))

;; Each thing of a row with its middle, when the row is set around the middle of the picture.
(define (middles-in row width)
  (define wide (- (for/sum ([id (in-list row)]) (+ beside (width id))) beside))
  (for/fold ([middles '()] [left (/ wide -2)] #:result (reverse middles)) ([id (in-list row)])
    (values (cons (cons id (+ left (/ (width id) 2))) middles) (+ left (width id) beside))))
