#lang racket/base
;; The pages: every link leads somewhere, a shared piece is the same on each page, and a missing fact stops the build.
(require rackunit racket/list racket/string "../model/web.rkt" "../documents/pages.rkt" "../documents/pieces.rkt"
         "../documents/pictures.rkt" "samples.rkt")

(define files (pages small #:of "notes" #:way-home "../../"))
(define (broken files) (broken-links files #:way-home "../../"))
(define (page name) (hash-ref files name))

(check-equal? (broken files) '())
(check-equal? (hash-count files) (+ 3 2 (* 2 (length clusters)) (* 2 (length things))))
(check-equal? (broken (hash-remove files "pictures/group-base.svg")) '(("group-base.md" . "pictures/group-base.svg")))
(check-equal? (pages small #:of "notes" #:way-home "../../") files)
(check-equal? (page "pictures/thing-saw.svg") (picture-around-thing small "saw"))

(test-case "one row, written once, on two pages"
  (define row (last (string-split (things-table small '("words")) "\n")))
  (check-true (string-contains? (page "group-base.md") row))
  (check-true (string-contains? (page "group-tools.md") row)))

(test-case "a thing's page says all its ties, both ways"
  (check-true (string-contains? (page "thing-plane.md") "- plane is built with [words](thing-words.md)"))
  (check-true (string-contains? (page "thing-plane.md") "- [saw](thing-saw.md) runs plane"))
  (check-true (string-contains? (page "thing-plan.md") "no ties")))

(test-case "a missing fact stops the build"
  (define silent (make-web '() (list (thing "saw" "saw" "" "tool" "place" "" "https://github.com/us/saw" "")) '() '()))
  (check-exn #rx"says no line.*saw" (lambda () (things-table silent '("saw"))))
  (check-exn #rx"no thing of that name" (lambda () (home-link small "glue"))))

(test-case "the page to click is served at the map's own address, and its old place leads there"
  (check-true (string-contains? (page "README.md") "(https://us.example/)"))
  (check-true (string-contains? (page "../index.html") "data-thing=\"saw\""))
  (check-true (string-contains? (page "web.html") "url=../"))
  (check-exn #rx"does not say where it is served.*saw" (lambda () (pages small #:of "saw" #:way-home "../../"))))
