#lang racket/base
;; What each renderer writes: everything in the scene, and nothing that breaks the format it writes.
(require rackunit racket/list racket/string json xml "../model/web.rkt" "../layout/scene.rkt" "../layout/choices.rkt"
         "../renders/svg.rkt" "../renders/forward.rkt" "../renders/markdown.rkt" "../renders/interactive.rkt" "samples.rkt")

(define (scene-of w #:say-links? [say? #t]) (picture-scene w (sizes w #:say-links? say?) 'high))
(define (drawn w #:say-links? [say? #t] #:key? [key? #t])
  (scene->svg (scene-of w #:say-links? say?) #:name "one" #:clusters '("tools" "base" "paper") #:key? key?))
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

(test-case "each link says what it means, or only the legend does; a page with its own switches has no legend"
  (check-equal? (count-of ">is built with<" picture) 3)
  (check-equal? (count-of ">is built with<" (drawn small #:say-links? #f)) 1)
  (check-equal? (count-of ">is built with<" (drawn small #:key? #f)) 2))

(test-case "two pictures on one page do not share an arrowhead's name"
  (check-true (string-contains? picture "id=\"one-to-runs\""))
  (check-true (string-contains? picture "url(#one-to-runs)")))

(test-case "a line that holds markup is written as text"
  (check-false (string-contains? (drawn (web-of "<script>&\"")) "<script>")))

(test-case "where everything stands is said in the words of the picture, a link by its place among the relations"
  (define places (scene->places (scene-of small)))
  (check-equal? (sort (map symbol->string (hash-keys (hash-ref places 'things))) string<?) (sort (map thing-id things) string<?))
  (check-equal? (hash-count (hash-ref places (quote circles))) (length clusters))
  (check-equal? (length (hash-ref places 'links)) (length relations))
  (for ([link (in-list (hash-ref places 'links))])
    (check-true (string-contains? picture (hash-ref link 'd))))
  (check-true (jsexpr? places)))

(test-case "Markdown: words from elsewhere stay words"
  (check-equal? (md-text "see [x](y.md) | <b> a_b\\ \n end") "see \\[x\\](y.md) \\| \\<b\\> a\\_b\\\\ end")
  (check-equal? (md-links (string-append (md-text "[x](y.md)") (md-link "a" "b.md") (md-image "c" "d.svg"))) '("b.md" "d.svg"))
  (check-equal? (md-table '("A" "B") '(("x" "y"))) "| A | B |\n| --- | --- |\n| x | y |"))

(define (a-level w line)
  (level "one" "One" "Some" line #t w (drawn w #:key? #f)
         (list (hasheq 'layout "web" 'router "curved" 'crossings 0 'places (scene->places (scene-of w))))))

(test-case "the page to click stands alone, and no line can break out of its data"
  (define line "<!--<script></script><b>")
  (define page (interactive-page "T" (list (a-level (web-of line) line)) #:findings (list) #:now "https://us.example/now.json"))
  (check-equal? (count-of "</script>" page) 2)
  (check-equal? (count-of "<!--" page) 0)
  (check-false (regexp-match? #rx"(src|href)=\"[^\"#]" page))
  (define data (string->jsexpr (second (regexp-match #rx"application/json\">(.*?)</script>" page))))
  (check-equal? (hash-ref (first (hash-ref (first (hash-ref data 'webs)) 'things)) 'line) line)
  (check-equal? (hash-ref (first (hash-ref data 'levels)) 'note) line))

(test-case "the choices of the page: each layout by its title once, each way of arrows, and when links speak"
  (define page (interactive-page "T" (list (a-level small "")) #:findings (list) #:now "https://us.example/now.json"))
  (check-equal? (count-of ">a web</option>" page) 1)
  (for ([title (in-list '("layers" "columns" "curved" "straight" "in lanes" "always" "of what you point at"))])
    (check-equal? (count-of (string-append ">" title "</option>") page) 1 title))
  (define data (string->jsexpr (second (regexp-match #rx"application/json\">(.*?)</script>" page))))
  (define view (first (hash-ref (first (hash-ref data 'levels)) 'views)))
  (check-equal? (map (lambda (field) (hash-ref view field)) '(layout title)) '("web" "a web")))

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

(test-case "links that go against a principle, and those that do not fit, are marked, and the key says what that means"
  (define s (scene-of small))
  (define r (list (first relations)))
  (check-false (regexp-match? #rx"link (against|unfit)" (scene->svg s #:name "x" #:clusters '())))
  (for ([picture (list (scene->svg s #:name "x" #:clusters '() #:against r) (scene->svg s #:name "x" #:clusters '() #:unfit r))]
        [class '("against" "unfit")] [says '("against a principle of ours" "a weak sign")])
    (check-true (string-contains? picture (string-append "class=\"link " class "\"")))
    (check-true (string-contains? picture (string-append "class=\"link key " class "\"")))
    (check-true (string-contains? picture says))))

(test-case "each kind of link has a look of its own, and a kind too many is refused"
  (define (with-kinds n)
    (define ids (for/list ([i (in-range n)]) (format "k~a" i)))
    (drawn (make-web (for/list ([id (in-list ids)]) (kind id id id)) (list (a-thing "a") (a-thing "b") (a-thing "c"))
                     (list (relation "a" "b" (list (tie "k0" 1))) (relation "b" "c" (list (tie (last ids) 1)))) '())))
  (define looks (regexp-match* #px"stroke=\"(#[0-9a-f]+)\" stroke-dasharray=\"[^\"]*\"" (with-kinds 8)))
  (check-equal? (length (remove-duplicates looks)) 2)
  (check-exn #rx"more kinds of link than looks" (lambda () (with-kinds 9))))
