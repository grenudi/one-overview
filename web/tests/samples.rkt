#lang racket/base
;; A small web for the tests: a saw and a plane built with a library, a base that keeps its records by the plane, and a
;; library that lies in two clusters. And what tests of layouts need: a size for every thing, webs without clusters, and a
;; flow.
(require "../model/web.rkt" "../model/flow.rkt" "../layout/placed.rkt" "../layout/geometry.rkt")
(provide kinds things relations clusters small a-thing one size line-of-three in-a-line a-flow)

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

(define (size _) (cons 80 30))

;; a runs c, and b stands between them.
(define line-of-three (make-web kinds (map a-thing '("a" "b" "c")) (list (one "a" "runs" "c")) '()))
(define in-a-line
  (placed line-of-three (hash "a" (box-at (point 0 0) 40 20) "b" (box-at (point 0 100) 60 20) "c" (box-at (point 0 200) 40 20)) '()))

(define a-flow
  (flow "make" "A making" "How a thing is made." "nowhere, 2026-01-01"
        (make-web kinds (list (a-thing "wish" "intent") (a-thing "work" "thing-that-runs")) (list (one "wish" "runs" "work"))
                  (list (cluster "intent" "A wish" "What should be so." '("wish") '("wish"))
                        (cluster "thing-that-runs" "Runs" "What does work." '("work") '("work"))))))
