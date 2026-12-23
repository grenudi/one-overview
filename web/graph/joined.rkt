#lang racket/base
;; A flat graph made one block, by helping links and helping nodes that keep it flat: ways of drawing ask for a graph that no
;; single node holds together. Where a node holds several blocks together, a neighbour of it in each is tied to the others'.
(require racket/contract/base racket/list "links.rkt" "blocks.rkt")
(provide (contract-out
          [joined (-> (and/c (listof link/c) pair?) (listof link/c))]
          [helper? (-> string? boolean?)]))

;; No name of a thing begins so.
(define mark "\u0000")
(define (helper n) (string-append mark (number->string n)))
(define (helper? id) (and (positive? (string-length id)) (string=? (substring id 0 1) mark)))

(define (joined links)
  (let join ([links (in-one-part links)] [n 0])
    (define parts (blocks links))
    (define holds (findf (lambda (id) (pair? (cdr (parts-of id parts)))) (nodes links)))
    (cond
      [holds
       (define near (for/list ([part (in-list (parts-of holds parts))]) (first (hash-ref (neighbours part) holds))))
       (if (null? (cddr near))
           (join (cons (link (first near) (second near)) links) n)
           (join (append (map (lambda (id) (link (helper n) id)) near) links) (add1 n)))]
      ;; one link alone bounds no area
      [(null? (cdr links)) (list* (link (helper n) (caar links)) (link (helper n) (cdar links)) links)]
      [else links])))

(define (parts-of id parts) (filter (lambda (part) (ormap (lambda (l) (or (equal? id (car l)) (equal? id (cdr l)))) part)) parts))

;; Parts that nothing ties are tied by their first nodes.
(define (in-one-part links)
  (define near (neighbours links))
  (define-values (firsts _)
    (for/fold ([firsts '()] [seen (hash)]) ([id (in-list (nodes links))] #:unless (hash-ref seen id #f))
      (values (cons id firsts)
              (let spread ([open (list id)] [seen (hash-set seen id #t)])
                (if (null? open)
                    seen
                    (let ([new (filter (lambda (n) (not (hash-ref seen n #f))) (hash-ref near (car open)))])
                      (spread (append new (cdr open)) (for/fold ([seen seen]) ([n (in-list new)]) (hash-set seen n #t)))))))))
  (append (for/list ([a (in-list firsts)] [b (in-list (cdr firsts))]) (link a b)) links))
