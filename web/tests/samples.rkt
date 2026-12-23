#lang racket/base
;; A small web for the tests: a saw and a plane built with a library, a base that keeps its records by the plane, and a
;; library that lies in two clusters.
(require "../model/web.rkt")
(provide kinds things relations clusters small)

(define (a-thing id [nature "thing-at-rest"])
  (thing id id (string-append "what " id " is for") "tool" nature "" (string-append "https://github.com/us/" id) (if (equal? id "notes") "https://us.example/" "")))
(define things (list (a-thing "saw") (a-thing "plane") (a-thing "words") (a-thing "notes" "place") (a-thing "plan" "intent") (a-thing "trial" "evidence")))
(define kinds
  (list (kind "built-with" "is built with" "Compiled with it.") (kind "runs" "runs" "Starts it.") (kind "follows" "keeps its records by" "Laid out by it.")))
(define (one from kind to) (relation from to (list (tie kind 1))))
(define relations
  (list (one "saw" "built-with" "words")
        (one "plane" "built-with" "words")
        (one "saw" "runs" "plane")
        (one "notes" "follows" "plane")))
(define clusters
  (list (cluster "tools" "Tools" "What cuts." '("saw" "plane") '("saw" "plane" "words"))
        (cluster "base" "Base" "What is below." '("words") '("words"))
        (cluster "paper" "Paper" "What is written." '("notes" "plan" "trial") '("notes" "plan" "trial"))))
(define small (make-web kinds things relations clusters))
