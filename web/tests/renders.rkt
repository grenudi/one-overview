#lang racket/base
;; What each renderer writes: everything in the scene, and nothing that breaks the format it writes.
(require rackunit racket/list racket/string json xml "../model/web.rkt" "../layout/scene.rkt"
         "../renders/svg.rkt" "../renders/forward.rkt" "../renders/markdown.rkt" "../renders/interactive.rkt" "samples.rkt")

(define (drawn w #:say-links? [say? #t])
  (scene->svg (compose-scene w (sizes w #:say-links? say?) 'near)
              #:name "one" #:clusters '("tools" "base" "paper")))
(define picture (drawn small))
(define (count-of needle text) (length (regexp-match* (regexp-quote needle) text)))
(define (root-of text) (element-name (document-element (read-xml (open-input-string text)))))
(define (web-of line) (make-web kinds (list (thing "a" "a" line "tool" "place" "" #f "")) '() '()))

(test-case "the picture is XML, and holds each thing, link and cluster once"
  (check-equal? (root-of picture) 'svg)
  (check-equal? (count-of "data-thing=" picture) (length things))
  (check-equal? (count-of "data-from=" picture) (length relations))
  (check-equal? (count-of "data-cluster=" picture) (length clusters)))

(test-case "an empty web and a lone thing are pictures too"
  (check-equal? (root-of (drawn (make-web '() '() '() '()))) 'svg)
  (check-equal? (count-of "data-thing=" (drawn (web-of "")) ) 1))

(test-case "each link says what it means, or only the legend does"
  (check-equal? (count-of ">is built with<" picture) 3)
  (check-equal? (count-of ">is built with<" (drawn small #:say-links? #f)) 1))

(test-case "two pictures on one page do not share an arrowhead's name"
  (check-true (string-contains? picture "id=\"one-to-runs\""))
  (check-true (string-contains? picture "url(#one-to-runs)")))

(test-case "a line that holds markup is written as text"
  (check-false (string-contains? (drawn (web-of "<script>&\"")) "<script>")))

(test-case "Markdown: words from elsewhere stay words"
  (check-equal? (md-text "see [x](y.md) | <b> a_b\\ \n end") "see \\[x\\](y.md) \\| \\<b\\> a\\_b\\\\ end")
  (check-equal? (md-links (string-append (md-text "[x](y.md)") (md-link "a" "b.md") (md-image "c" "d.svg"))) '("b.md" "d.svg"))
  (check-equal? (md-table '("A" "B") '(("x" "y"))) "| A | B |\n| --- | --- |\n| x | y |"))

(test-case "the page to click stands alone, and no line can break out of its data"
  (define line "<!--<script></script><b>")
  (define page (interactive-page "T" (web-of line) (list (level "one" "One" (drawn (web-of line)) #f))))
  (check-equal? (count-of "</script>" page) 2)
  (check-equal? (count-of "<!--" page) 0)
  (check-false (regexp-match? #rx"(src|href)=\"[^\"#]" page))
  (define data (second (regexp-match #rx"application/json\">(.*?)</script>" page)))
  (check-equal? (hash-ref (first (hash-ref (string->jsexpr data) 'things)) 'line) line))

(test-case "one link of several ties says each, on its own line, and can be found by each"
  (define both (drawn (make-web kinds things (list (relation "saw" "plane" (list (tie "built-with" 3) (tie "runs" 1)))) '())))
  (check-equal? (count-of "data-from=" both) 1)
  (check-true (string-contains? both "data-kind=\"built-with runs\""))
  (check-true (string-contains? both ">is built with ×3<"))
  (check-true (string-contains? both ">in more ways than one<")))

(test-case "a thing says how it stands when that is worth saying"
  (check-true (string-contains? (drawn (make-web '() (list (thing "a" "a" "" "tool" "place" "retired" #f "")) '() '())) ">a (retired)<")))

(test-case "a forward takes its reader on, with and without the refresh"
  (check-regexp-match #rx"content=\"0; url=../\".*<a href=\"../\">" (forward-page "../")))
