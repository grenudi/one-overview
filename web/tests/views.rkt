#lang racket/base
;; What each level of detail shows.
(require rackunit racket/list "../model/web.rkt" "../views/levels.rkt" "samples.rkt")

(define (names w) (sort (map thing-id (web-things w)) string<?))

(test-case "the clusters as things, their relations counted, none to itself"
  (define w (as-clusters small))
  (check-equal? (names w) '("base" "paper" "tools"))
  (check-equal? (map (lambda (r) (list (relation-from r) (relation-kind r) (relation-to r) (relation-count r))) (web-relations w))
                '(("tools" "built-with" "base" 2) ("paper" "follows" "tools" 1))))

(test-case "around a cluster: its things, what they are tied to, and only the relations that touch it"
  (define w (around-cluster small "paper"))
  (check-equal? (names w) '("notes" "plan" "plane" "trial"))
  (check-equal? (map relation-kind (web-relations w)) '("follows"))
  (check-equal? (cluster-members (web-cluster w "tools")) '("plane")))

(test-case "around a thing: all its relations, both ways"
  (define w (around-thing small "plane"))
  (check-equal? (names w) '("notes" "plane" "saw" "words"))
  (check-equal? (length (web-relations w)) 3))

(check-exn #rx"no cluster of that name" (lambda () (around-cluster small "glue")))
