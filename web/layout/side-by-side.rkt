#lang racket/base
;; What f gives for each of some things, in their order, each worked out on a processor of its own as far as there are any.
;; For work that shares nothing: a layout does not wait for another.
(require racket/contract/base)
(provide (contract-out [side-by-side (-> (-> any/c any/c) list? list?)]))

(define (side-by-side f ones)
  (define at-work (for/list ([one (in-list ones)]) (thread (lambda () (with-handlers ([exn:fail? values]) (f one))) #:pool 'own #:keep 'results)))
  (for/list ([t (in-list at-work)])
    (define given (thread-wait t))
    (if (exn:fail? given) (raise given) given)))
