#lang racket/base
;; What is written is what is there, and a change, a loss or a stray is seen.
(require rackunit racket/file "../written.rkt")

(define folder (make-temporary-directory))
(define files (hash "a.md" "A" "pictures/b.svg" "B"))
(dynamic-wind
 void
 (lambda ()
   (check-equal? (not-as-written files (build-path folder "nowhere")) '(("a.md" . "is not written") ("pictures/b.svg" . "is not written")))
   (write-pages files folder)
   (check-equal? (not-as-written files folder) '())
   (check-equal? (not-as-written (hash-set files "a.md" "other") folder) '(("a.md" . "is not what the rows write")))
   (check-equal? (not-as-written (hash-remove files "a.md") folder) '(("a.md" . "is no page any more: remove it"))))
 (lambda () (delete-directory/files folder)))
