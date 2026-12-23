#lang racket/base
;; What each level of detail shows.
(require rackunit racket/list "../model/web.rkt" "../views/levels.rkt" "samples.rkt")

(define (names w) (sort (map thing-id (web-things w)) string<?))
(define (said w)
  (for/list ([r (in-list (web-relations w))])
    (list* (relation-from r) (relation-to r) (map (lambda (t) (cons (tie-kind t) (tie-count t))) (relation-ties r)))))

(test-case "the clusters as things: one relation between two, its kinds counted, none to itself"
  (define also (make-web kinds things (cons (relation "plane" "words" (list (tie "runs" 1))) relations) clusters))
  (check-equal? (names (as-clusters also)) '("base" "paper" "tools"))
  (check-equal? (said (as-clusters also)) '(("tools" "base" ("built-with" . 2) ("runs" . 1)) ("paper" "tools" ("follows" . 1)))))

(test-case "around a cluster: its things, what they are tied to, and only the relations that touch it"
  (define w (around-cluster small "paper"))
  (check-equal? (names w) '("notes" "plan" "plane" "trial"))
  (check-equal? (said w) '(("notes" "plane" ("follows" . 1))))
  (check-equal? (cluster-members (web-cluster w "tools")) '("plane")))

(test-case "around a thing: all its relations, both ways"
  (define w (around-thing small "plane"))
  (check-equal? (names w) '("notes" "plane" "saw" "words"))
  (check-equal? (length (web-relations w)) 3))

(check-exn #rx"no cluster of that name" (lambda () (around-cluster small "glue")))

(test-case "some things among themselves: only the relations between them"
  (define few (among small '("saw" "words" "notes")))
  (check-equal? (map thing-id (web-things few)) '("saw" "words" "notes"))
  (check-equal? (web-relations few) (list (one "saw" "built-with" "words"))))
