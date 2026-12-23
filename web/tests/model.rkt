#lang racket/base
;; A web is whole, or it is refused.
(require rackunit "../model/web.rkt" "../model/flow.rkt" "samples.rkt")

(define-syntax-rule (refused why things relations clusters) (check-exn why (lambda () (make-web kinds things relations clusters))))
(define (ties from to [kind "runs"]) (relation from to (list (tie kind 1))))
(define (of own members) (cluster "c" "C" "" own members))

(check-equal? (thing-line (web-thing small "saw")) "what saw is for")
(check-equal? (kind-means (web-kind small "runs")) "Starts it.")
(refused #rx"kind is named.*\"eats\"" things (list (ties "saw" "plane" "eats")) '())
(refused #rx"not in the web.*\"glue\"" things (list (ties "saw" "glue")) '())
(refused #rx"not in the web.*\"glue\"" things '() (list (of '() '("glue"))))
(refused #rx"two things have one name" (cons (car things) things) '() '())
(refused #rx"tied to itself" things (list (ties "saw" "saw")) '())
(refused #rx"no members" things '() (list (of '() '())))
(refused #rx"a member twice" things '() (list (of '("saw") '("saw" "saw"))))
(refused #rx"own thing is not its member" things '() (list (of '("saw") '("plane"))))
(refused #rx"two clusters have one name" things '() (list (of '() '("saw")) (of '() '("plane"))))
(check-exn #rx"no thing of that name" (lambda () (web-thing small "glue")))

(test-case "a flow is a web with what it is and what it was read from"
  (check-equal? (flow-id a-flow) "make")
  (check-equal? (flow-read-from a-flow) "nowhere, 2026-01-01")
  (check-equal? (map cluster-id (web-clusters (flow-web a-flow))) '("intent" "thing-that-runs")))
