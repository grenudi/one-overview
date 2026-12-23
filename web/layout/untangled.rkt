#lang racket/base
;; Putting rows of things in an order in which their links cross little. The rows are gone through down and up again, each
;; sorted by where its things' neighbours stand now; of all the orders met on the way the one with the fewest crossings is
;; kept.
(require racket/contract/base racket/list "../model/web.rkt" "placed.rkt" "path.rkt" "straight.rkt")
(provide (contract-out
          [untangled (-> web? (listof (listof string?)) (-> (listof (listof string?)) placed?) (-> placed? string? real?) placed?)]))

(define sweeps 10)

;; place: the layout for rows in some order. along-row: how far along its row a thing stands in it.
(define (untangled w rows place along-row)
  (define near (neighbours w))
  (define (tangle p) (crossings p (straight p)))
  (define first-placed (place rows))
  (for*/fold ([best first-placed] [least (tangle first-placed)] [rows rows] [now first-placed] #:result best)
             ([sweep (in-range sweeps)] [step (in-range (length rows))])
    (define i (if (even? sweep) step (- (length rows) step 1)))
    (define (wanted id)
      (define others (hash-ref near id (list id)))
      (/ (for/sum ([other (in-list others)]) (along-row now other)) (length others)))
    (define sorted (list-set rows i (sort (list-ref rows i) < #:key wanted #:cache-keys? #t)))
    (define p (if (equal? sorted rows) now (place sorted)))
    (define count (if (eq? p now) least (tangle p)))
    (if (< count least) (values p count sorted p) (values best least sorted p))))

(define (neighbours w)
  (for/fold ([near (hash)]) ([r (in-list (web-relations w))])
    (define (also near id other) (hash-update near id (lambda (others) (cons other others)) '()))
    (also (also near (relation-from r) (relation-to r)) (relation-to r) (relation-from r))))
