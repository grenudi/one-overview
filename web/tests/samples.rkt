#lang racket/base
;; A small web for the tests: a saw and a plane built with a library, a base that keeps its records by the plane, and a
;; library that lies in two clusters.
(require "../model/web.rkt")
(provide things relations clusters small)

(define (a-thing id [nature "thing-at-rest"])
  (thing id id (string-append "what " id " is for") "tool" nature "" (string-append "https://github.com/us/" id)))
(define things (list (a-thing "saw") (a-thing "plane") (a-thing "words") (a-thing "notes" "place") (a-thing "plan" "intent") (a-thing "trial" "evidence")))
(define relations
  (list (relation "saw" "built-with" "is built with" "words" 1)
        (relation "plane" "built-with" "is built with" "words" 1)
        (relation "saw" "runs" "runs" "plane" 1)
        (relation "notes" "follows" "keeps its records by" "plane" 1)))
(define clusters
  (list (cluster "tools" "Tools" "What cuts." '("saw" "plane") '("saw" "plane" "words"))
        (cluster "base" "Base" "What is below." '("words") '("words"))
        (cluster "paper" "Paper" "What is written." '("notes" "plan" "trial") '("notes" "plan" "trial"))))
(define small (make-web things relations clusters))
