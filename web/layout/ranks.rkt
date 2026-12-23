#lang racket/base
;; The order the relations give the things: each comes before what it uses. Where they run in a circle, one of them has to
;; point back.
(require racket/contract/base racket/list racket/set "../model/web.rkt")
(provide (contract-out [ranks (-> web? (hash/c string? exact-nonnegative-integer?))]))

;; A thing nothing uses comes just before the first thing it uses, not at the very start.
(define (ranks w)
  (define after (forward-relations w))
  (define (nexts id) (hash-ref after id '()))
  (define ids (map thing-id (web-things w)))
  (define used (list->set (append* (hash-values after))))
  (define depth (longest-from-the-start ids after))
  (for/hash ([id (in-list ids)])
    (values id (if (or (set-member? used id) (null? (nexts id)))
                   (hash-ref depth id)
                   (sub1 (apply min (map (lambda (next) (hash-ref depth next)) (nexts id))))))))

;; What each thing uses, without the relations that would close a circle: those met again while still on the way down.
(define (forward-relations w)
  (define uses (for/fold ([uses (hash)]) ([r (in-list (web-relations w))]) (hash-update uses (relation-from r) (lambda (l) (cons (relation-to r) l)) '())))
  (define-values (kept done)
    (for/fold ([kept (hash)] [done (set)]) ([t (in-list (web-things w))])
      (let down ([id (thing-id t)] [way '()] [kept kept] [done done])
        (if (set-member? done id)
            (values kept done)
            (for/fold ([kept kept] [done done] #:result (values kept (set-add done id)))
                      ([next (in-list (reverse (remove-duplicates (hash-ref uses id '()))))] #:unless (member next (cons id way)))
              (down next (cons id way) (hash-update kept id (lambda (l) (cons next l)) '()) done))))))
  kept)

(define (longest-from-the-start ids after)
  (let settle ([depth (for/hash ([id (in-list ids)]) (values id 0))])
    (define deeper
      (for*/fold ([depth depth]) ([id (in-list ids)] [next (in-list (hash-ref after id '()))])
        (hash-update depth next (lambda (d) (max d (add1 (hash-ref depth id)))))))
    (if (equal? deeper depth) depth (settle deeper))))
