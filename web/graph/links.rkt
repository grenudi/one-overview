#lang racket/base
;; Links between nodes, without direction: two names, the smaller first, so that one link is written in one way only. The
;; modules of this folder know nothing else: neither things nor pictures.
(require racket/contract/base racket/list)
(provide link/c
         (contract-out
          [link (-> string? string? link/c)]
          [nodes (-> (listof link/c) (listof string?))]
          [neighbours (-> (listof link/c) (hash/c string? (listof string?)))]))

(define link/c (cons/c string? string?))
(define (link a b) (if (string<? a b) (cons a b) (cons b a)))

;; Each node once, in the order of the alphabet: whatever goes through them comes out the same every time.
(define (nodes links) (sort (remove-duplicates (append (map car links) (map cdr links))) string<?))

(define (neighbours links)
  (define near
    (for/fold ([near (hash)]) ([l (in-list links)])
      (define (also near a b) (hash-update near a (lambda (others) (cons b others)) '()))
      (also (also near (car l) (cdr l)) (cdr l) (car l))))
  (for/hash ([(id others) (in-hash near)]) (values id (sort (remove-duplicates others) string<?))))
