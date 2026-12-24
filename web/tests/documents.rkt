#lang racket/base
;; The pages: every link leads somewhere, a shared piece is the same on each page, and a missing fact stops the build.
(require rackunit json racket/list racket/string "../model/web.rkt" "../documents/pages.rkt" "../documents/pieces.rkt"
         "../documents/pictures.rkt" "../judgements/judgement.rkt" "../judgements/all.rkt" "samples.rkt")

(define reading (roles '("tool") '() '("built-with" "runs")))
(define (made w) (pages w (list a-flow) reading (judged judgements w reading '()) #:of "notes" #:way-home "../../"))
(define files (made small))
(define (broken files) (broken-links files #:way-home "../../"))
(define (page name) (hash-ref files name))

(check-equal? (broken files) '())
(check-equal? (hash-count files) (+ 4 2 (* 2 (length clusters)) (* 2 (length things))))
(check-equal? (broken (hash-remove files "pictures/group-base.svg")) '(("group-base.md" . "pictures/group-base.svg")))
(check-equal? (made small) files)
(check-equal? (page "pictures/thing-saw.svg") (picture-around-thing small "saw"))
(for ([picture (list (picture-of-groups small) (picture-of-everything small) (picture-around-group small "tools"))])
  (check-true (string-prefix? picture "<svg ")))

(test-case "one row, written once, on two pages"
  (define row (last (string-split (things-table small '("words")) "\n")))
  (check-true (string-contains? (page "group-base.md") row))
  (check-true (string-contains? (page "group-tools.md") row)))

(test-case "a thing's page says all its ties, both ways"
  (check-true (string-contains? (page "thing-plane.md") "- plane is built with [words](thing-words.md)"))
  (check-true (string-contains? (page "thing-plane.md") "- [saw](thing-saw.md) runs plane"))
  (check-true (string-contains? (page "thing-plan.md") "no ties")))

(test-case "every page of a place leads to how it stands now, read from the map's branch now"
  (check-true (string-contains? (page "thing-saw.md") "(https://github.com/us/notes/blob/now/now/thing-saw.md)"))
  (check-true (string-contains? (page "README.md") "(https://github.com/us/notes/blob/now/now/README.md)"))
  (check-true (string-contains? (page "../index.html") "https://raw.githubusercontent.com/us/notes/now/now.json")))

(test-case "a missing fact stops the build"
  (define silent (make-web '() (list (thing "saw" "saw" "" "tool" "place" "" "https://github.com/us/saw" "")) '() '()))
  (check-exn #rx"says no line.*saw" (lambda () (things-table silent '("saw"))))
  (check-exn #rx"no thing of that name" (lambda () (home-link small "glue"))))

(test-case "a picture to choose views of comes with where its parts stand in each"
  (define-values (picture views) (to-choose "all" small small #:against (list (first relations))))
  (check-equal? (length (regexp-match* #rx"class=\"link against\"" picture)) 1)
  (check-true (string-contains? picture "data-thing=\"saw\""))
  (check-false (string-contains? picture "class=\"link key\""))
  (check-equal? (map (lambda (v) (hash-ref v 'layout)) (filter (lambda (v) (hash-ref v 'asked)) views)) '("flat"))
  (for ([v (in-list views)])
    (check-equal? (hash-count (hash-ref (hash-ref v 'places) 'things)) (length things))
    (check-equal? (length (hash-ref (hash-ref v 'places) 'links)) (length relations))))

(test-case "the page to click shows the groups, everything, each group and each flow"
  (define data (string->jsexpr (second (regexp-match #rx"application/json\">(.*?)</script>" (page "../index.html")))))
  (check-equal? (map (lambda (l) (hash-ref l 'id)) (hash-ref data 'levels))
                '("groups" "everything" "group-tools" "group-base" "group-paper" "flow-make"))
  (check-true (string-contains? (page "../index.html") "label=\"Flows: from a wish to something observed\""))
  (check-true (string-contains? (page "../index.html") ">Flow: a making<")))

(test-case "a finding is on its page, in its picture, and in the page to click"
  (define w (make-web kinds things (append relations (list (one "plane" "runs" "saw"))) clusters))
  (define made-of (made w))
  (check-true (string-contains? (hash-ref made-of "judgements.md") "These need each other: saw runs plane, plane runs saw."))
  (check-true (string-contains? (hash-ref made-of "pictures/judgements.svg") "link against"))
  (check-true (string-contains? (hash-ref made-of "../index.html") "every-layer-is-a-top"))
  (check-false (hash-has-key? files "pictures/judgements.svg")))

(test-case "the page to click is served at the map's own address, and its old place leads there"
  (check-true (string-contains? (page "README.md") "(https://us.example/)"))
  (check-true (string-contains? (page "../index.html") "data-thing=\"saw\""))
  (check-true (string-contains? (page "web.html") "url=../"))
  (check-exn #rx"does not say where it is served.*saw" (lambda () (pages small '() reading '() #:of "saw" #:way-home "../../"))))
