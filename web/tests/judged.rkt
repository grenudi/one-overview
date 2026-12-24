#lang racket/base
;; The page of findings: every judgement with what it looked at, each finding with its reason and how it stands, and that a
;; link which does not fit flat is no finding.
(require rackunit racket/string "../model/web.rkt" "../judgements/judgement.rkt" "../judgements/all.rkt" "../documents/judged.rkt" "samples.rkt")

(define reading (roles '("tool") '("box of tools") '("built-with" "runs")))
(define w (make-web kinds (list (a-thing "saw") (struct-copy thing (a-thing "box") [sort "box of tools"])) (list (one "saw" "runs" "box")) '()))
(define (page knowns) (define f (judged judgements w reading knowns)) (page-of-findings w reading judgements f #:picture "pictures/judgements.svg" #:flatness '(("everything" 12 2 2) ("a thick one" 90 20 4)) #:way-home "../../"))
(define (said stands) (list (known "tool-on-bundle" "saw" "box" stands "It is only a name." "us/tools, item box" "2026-01-02")))

(for ([j (in-list judgements)])
  (check-true (string-contains? (page '()) (string-append "## " (judgement-title j))))
  (check-true (string-contains? (page '()) (judgement-principle j))))
(check-true (string-contains? (page '()) "saw runs box, a bundle"))
(check-true (string-contains? (page '()) "New: nobody has said"))
(check-true (string-contains? (page '()) "found nothing"))
(check-true (string-contains? (page '()) "| everything | 12 | 2 |"))
(check-true (string-contains? (page '()) "| a thick one | 90 | 20 or fewer, at least 4 |"))
(check-true (string-contains? (page (said "to-change")) "To change, said on 2026-01-02: It is only a name. Tracked at us/tools, item box."))
(check-true (string-contains? (page (said "right")) "Right as it is"))

(define (findings knowns) (judged judgements w reading knowns))
(check-equal? (against (findings '())) (web-relations w))
(check-equal? (against (findings (said "to-change"))) (web-relations w))
(check-equal? (against (findings (said "right"))) '())
(check-equal? (concerned (findings '())) '("saw" "box"))
(check-equal? (map (lambda (h) (hash-ref h 'principle)) (apply append (map finding->jsexpr (findings '())))) '("a-tool-needs-no-bundle"))
