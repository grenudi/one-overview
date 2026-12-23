#lang racket/base
;; racket web/main.rkt write    reads the base here and writes the pages under docs/web/
;; racket web/main.rkt check    changes nothing, and fails when a page is not what the rows write or a link leads nowhere
(require racket/list "sources/tad.rkt" "judgements/judgement.rkt" "judgements/all.rkt" "documents/pages.rkt" "written.rkt")

(define folder (build-path "docs" "web"))
(define way-home "../../")

(define (refuse problems)
  (for ([p (in-list problems)]) (eprintf "~a ~a\n" (car p) (cdr p)))
  (unless (null? problems) (exit 1)))

(module+ main
  (define verb (vector->list (current-command-line-arguments)))
  (unless (member verb '(("write") ("check")))
    (eprintf "usage: racket web/main.rkt write|check\n")
    (exit 2))
  (define-values (w roles knowns) (values (read-web (current-directory)) (read-roles (current-directory)) (read-known (current-directory))))
  (define findings (judged judgements w roles knowns))
  (refuse (for/list ([k (in-list (found-no-more knowns findings))])
            (cons (string-append (known-judgement k) ": " (known-from k) " to " (known-to k)) "is found no more: take its row out (ikb remove known_findings)")))
  (define files (pages w (read-flows (current-directory)) roles findings #:of "one-overview" #:way-home way-home))
  (refuse (for/list ([b (in-list (broken-links files #:way-home way-home))]) (cons (car b) (string-append "links to a page that is not there: " (cdr b)))))
  (when (equal? verb '("write")) (write-pages files folder))
  (refuse (not-as-written files folder))
  (printf "~a pages and pictures, as the rows write them\n" (hash-count files)))
