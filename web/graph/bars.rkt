#lang racket/base
;; A flat drawing in which nothing can cross: each node is a level bar, each link stands upright between two bars, and no link
;; stands in another node's bar. After Tamassia and Tollis, 1986: number the nodes so that each but the first and the last
;; lies between two neighbours; then how far up a node stands is the longest way to it from the first, and how far right a
;; link stands is the longest way to it over the faces from the left.
(require racket/contract/base racket/list "links.rkt" "faces.rkt")
(provide (contract-out
          [struct bar ([level exact-nonnegative-integer?] [from real?] [to real?])]
          [bars (-> (listof link/c) string? #:width (-> string? real?) #:room (-> link/c real?)
                    (values (hash/c string? bar?) (hash/c link/c real?)))]
          [between-order (-> (listof link/c) string? string? (listof string?))]))

;; level: how many bars lie below. from, to: the stretch that is the node's own, at least its width.
(struct bar (level from to) #:transparent)

;; links: one block, flat, with a circle in it. bottom: the node to stand lowest. room: how much of the width a link takes.
(define (bars links bottom #:width width #:room room)
  (define top (last (sort (hash-ref (neighbours links) bottom) > #:key (lambda (id) (length (hash-ref (neighbours links) id))))))
  (define order (for/hash ([id (in-list (between-order links bottom top))] [i (in-naturals)]) (values id i)))
  (define (before? a b) (< (hash-ref order a) (hash-ref order b)))
  (define rounds (or (faces links) (raise-arguments-error 'bars "links that cannot be drawn flat" "links" links)))
  (define turning (for/list ([round (in-list rounds)]) (map list (cons (last round) (drop-right round 1)) round (append (cdr round) (list (car round))))))
  ;; the face to the left of each step from one node to the next
  (define left-of (for*/hash ([(corners i) (in-indexed turning)] [c (in-list corners)]) (values (cons (second c) (third c)) i)))
  (define outside (hash-ref left-of (cons bottom top)))
  (define (as-right i) (if (eqv? i outside) 'right i))
  (define (as-left i) (if (eqv? i outside) 'left i))
  (define (upward l) (if (before? (car l) (cdr l)) l (cons (cdr l) (car l))))
  (define (link-left l) (as-left (hash-ref left-of (upward l))))
  (define (link-right l) (define up (upward l)) (as-right (hash-ref left-of (cons (cdr up) (car up)))))
  ;; the two faces where a node's links from below give way to those going up
  (define sides
    (for*/fold ([sides (hash bottom '(left . right) top '(left . right))]) ([(corners i) (in-indexed turning)] [c (in-list corners)])
      (define-values (a id b) (apply values c))
      (define (with side) (hash-update sides id side '(#f . #f)))
      (cond
        [(member id (list bottom top)) sides]
        [(and (before? a id) (before? id b)) (with (lambda (s) (cons i (cdr s))))]
        [(and (before? b id) (before? id a)) (with (lambda (s) (cons (car s) (as-right i))))]
        [else sides])))
  (define across
    (longest-ways (append (for/list ([l (in-list links)]) (list (link-left l) (link-right l) (room l)))
                          (for/list ([(id s) (in-hash sides)]) (list (car s) (cdr s) (width id))))))
  (define up (longest-ways (for/list ([l (in-list links)]) (let ([u (upward l)]) (list (car u) (cdr u) 1)))))
  (values (for/hash ([(id s) (in-hash sides)]) (values id (bar (up id) (across (car s)) (across (cdr s)))))
          (for/hash ([l (in-list links)]) (values l (across (link-left l))))))

;; How long the longest way to each place is, over steps of (from to length) that never lead back.
(define (longest-ways steps)
  (define to (for/fold ([to (hash)]) ([s (in-list steps)]) (hash-update to (second s) (lambda (l) (cons s l)) '())))
  (define known (make-hash))
  (define (longest place)
    (hash-ref! known place (lambda () (for/fold ([far 0]) ([s (in-list (hash-ref to place '()))]) (max far (+ (longest (first s)) (third s)))))))
  longest)

;; The nodes of a block in an order in which each but the first and the last has a neighbour before it and one after it. By
;; Tarjan, 1986: going down from the first, the last being met at once, each node goes beside the one it was reached from,
;; before or after it by where the highest node it leads back to went.
(define (between-order links start end)
  (define near (neighbours links))
  (define depth (make-hash))
  (define reached-from (make-hash))
  (define low (make-hash))
  (define met '())
  (let down ([id start])
    (hash-set! depth id (hash-count depth))
    (hash-set! low id id)
    (set! met (cons id met))
    (define (higher! other) (when (< (hash-ref depth other) (hash-ref depth (hash-ref low id))) (hash-set! low id other)))
    (for ([next (in-list (if (equal? id start) (cons end (remove end (hash-ref near id))) (hash-ref near id)))])
      (cond
        [(not (hash-ref depth next #f))
         (hash-set! reached-from next id)
         (down next)
         (higher! (hash-ref low next))]
        [(not (equal? next (hash-ref reached-from id #f))) (higher! next)])))
  (define goes-before (make-hash (list (cons start #t))))
  (for/fold ([order (list start end)]) ([id (in-list (reverse met))] #:unless (member id (list start end)))
    (define parent (hash-ref reached-from id))
    (define before (hash-ref goes-before (hash-ref low id) #f))
    (hash-set! goes-before parent (not before))
    (append* (for/list ([other (in-list order)])
               (cond [(not (equal? other parent)) (list other)] [before (list id parent)] [else (list parent id)])))))
