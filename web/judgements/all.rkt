#lang racket/base
;; The judgements there are. A new one is a module of its own and a word here.
(require racket/contract/base "judgement.rkt" "tool-on-bundle.rkt" "need-in-a-circle.rkt" "two-routes.rkt")
(provide (contract-out [judgements (listof judgement?)]))
(define judgements (list tool-on-bundle need-in-a-circle two-routes))
