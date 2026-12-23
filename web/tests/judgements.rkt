#lang racket/base
;; The judgements, on small webs in which what is wrong is known: they find that, and nothing else.
(require rackunit racket/list "../model/web.rkt" "../judgements/judgement.rkt" "../judgements/all.rkt" "../judgements/tool-on-bundle.rkt"
         "../judgements/need-in-a-circle.rkt" "../judgements/two-routes.rkt" "samples.rkt")

(define (sorted-thing id sort) (struct-copy thing (a-thing id) [sort sort]))
(define reading (roles '("tool" "library") '("bundle") '("built-with" "runs")))
(define (web-of . relations)
  (make-web (append kinds (list (kind "ships" "ships" "It carries it.")))
            (list (sorted-thing "saw" "tool") (sorted-thing "plane" "tool") (sorted-thing "words" "library") (sorted-thing "box" "bundle") (sorted-thing "notes" "knowledge base"))
            relations '()))
(define (found j w [knowns '()]) (judged (list j) w reading knowns))
(define (ties findings) (map (lambda (f) (map (lambda (r) (cons (relation-from r) (relation-to r))) (sign-relations (finding-sign f)))) findings))

(define sound
  (web-of (one "saw" "built-with" "words") (one "plane" "built-with" "words") (one "saw" "runs" "plane") (one "box" "ships" "saw")
          (one "box" "built-with" "words") (one "notes" "runs" "box") (one "saw" "follows" "box")))

(test-case "what is as it should be has no finding: a bundle needs tools, a base needs a bundle, a tool's records follow one"
  (check-equal? (judged judgements sound reading '()) '()))

(test-case "a tool or a library that needs a bundle is found, by building with it or by starting it"
  (check-equal? (ties (found tool-on-bundle (web-of (one "saw" "built-with" "box") (one "words" "runs" "box") (one "box" "ships" "saw"))))
                '((("saw" . "box")) (("words" . "box"))))
  (check-equal? (judgement-sure tool-on-bundle) 'broken))

(test-case "a circle of needs is one finding with all its ties; to be carried closes no circle"
  (check-equal? (ties (found need-in-a-circle (web-of (one "saw" "runs" "plane") (one "plane" "runs" "words") (one "words" "built-with" "saw") (one "saw" "built-with" "notes"))))
                '((("saw" . "plane") ("plane" . "words") ("words" . "saw"))))
  (check-equal? (found need-in-a-circle (web-of (one "saw" "runs" "box") (one "box" "ships" "saw"))) '()))

(test-case "one thing needed in two ways is found, said in one relation or in two; carried and needed is not"
  (check-equal? (ties (found two-routes (web-of (one "saw" "built-with" "plane") (one "saw" "runs" "plane")))) '((("saw" . "plane") ("saw" . "plane"))))
  (check-equal? (length (found two-routes (web-of (relation "saw" "plane" (list (tie "built-with" 1) (tie "runs" 1)))))) 1)
  (check-equal? (found two-routes (web-of (one "box" "ships" "saw") (one "box" "runs" "saw"))) '()))

(test-case "what was said of a finding stands with it, and is asked to go when the finding is gone"
  (define w (web-of (one "saw" "built-with" "box")))
  (define said (known "tool-on-bundle" "saw" "box" "right" "The box is only a name here." #f "2026-01-01"))
  (define of-another (known "two-routes" "saw" "box" "right" "Another judgement's." #f "2026-01-01"))
  (define findings (found tool-on-bundle w (list said of-another)))
  (check-equal? (map finding-known findings) (list said))
  (check-equal? (found-no-more (list said of-another) findings) (list of-another))
  (check-equal? (found-no-more (list said) (found tool-on-bundle sound (list said))) (list said)))

(test-case "each judgement names its principle, its reasons and what it looked at"
  (check-false (check-duplicates (map judgement-id judgements)))
  (check-equal? (length ((judgement-looks-at tool-on-bundle) sound reading)) 3)
  (check-equal? (in-words sound (first (web-relations sound))) "saw is built with words")
  (check-true (tool? sound reading "words"))
  (check-true (bundle? sound reading "box"))
  (check-equal? (length (needs sound reading)) 5))
