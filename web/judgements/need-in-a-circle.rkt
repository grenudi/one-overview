#lang racket/base
;; every-layer-is-a-top, asked of the ties: dependencies point downward, so nothing may need itself by way of others.
(require racket/contract/base racket/list racket/string "../model/web.rkt" "../graph/circles.rkt" "judgement.rkt")
(provide (contract-out [need-in-a-circle judgement?]))

(define need-in-a-circle
  (judgement
   "need-in-a-circle" "Things that need each other in a circle" "every-layer-is-a-top" "practices"
   "Dependencies point downward. In a circle there is no down: none of its things can be built, understood or released first."
   'look "The practice forbids it. How much harm it does is disputed: programs in circles failed twice as often in one large study, and in another circles harmed least of six signs."
   needs
   (lambda (w r)
     (define arrows (needs w r))
     (for/list ([round (in-list (circles (map (lambda (one) (cons (relation-from one) (relation-to one))) arrows)))])
       (define inside (filter (lambda (one) (and (member (relation-from one) round) (member (relation-to one) round))) arrows))
       (sign inside
             (string-append "These need each other: " (string-join (map (lambda (one) (in-words w one)) inside) ", ") ".")
             "Is each tie needed for the same step? A thing that is released by another which is built with it can start from the last release.")))))
