#lang racket/base
;; racket web/main.rkt write      reads the base here and writes the pages under docs/web/
;; racket web/main.rkt check      changes nothing, and fails when a page is not what the rows write or a link leads nowhere
;; racket web/main.rkt now DIR    writes under DIR how each place stood when `overview now` last read it
(require racket/list "sources/tad.rkt" "model/web.rkt" "judgements/judgement.rkt" "judgements/all.rkt" "documents/pages.rkt"
         "documents/now.rkt" "written.rkt")

(define folder (build-path "docs" "web"))
(define way-home "../../")
(define us "one-overview")

(define (refuse problems)
  (for ([p (in-list problems)]) (eprintf "~a ~a\n" (car p) (cdr p)))
  (unless (null? problems) (exit 1)))

(define (pages-of-the-web verb w)
  (define-values (roles knowns) (values (read-roles (current-directory)) (read-known (current-directory))))
  (define findings (judged judgements w roles knowns))
  (refuse (for/list ([k (in-list (found-no-more knowns findings))])
            (cons (string-append (known-judgement k) ": " (known-from k) " to " (known-to k)) "is found no more: take its row out (ikb remove known_findings)")))
  (define files (pages w (read-flows (current-directory)) roles findings #:of us #:way-home way-home))
  (refuse (for/list ([b (in-list (broken-links files #:way-home way-home))]) (cons (car b) (string-append "links to a page that is not there: " (cdr b)))))
  (when (equal? verb "write") (write-pages files folder))
  (refuse (not-as-written files folder))
  (printf "~a pages and pictures, as the rows write them\n" (hash-count files)))

(define (pages-of-now w into)
  (define places (read-now (current-directory)))
  (when (null? places) (refuse (list (cons "now:" "no place was read: run `overview now` first"))))
  (define self (web-thing w us))
  (define files (now-pages w places #:home (thing-home self) #:site (thing-site self)))
  (write-pages files into)
  (printf "~a files of how each place stands, under ~a\n" (hash-count files) into))

(module+ main
  (define said (vector->list (current-command-line-arguments)))
  (define (web) (read-web (current-directory)))
  (cond [(member said '(("write") ("check"))) (pages-of-the-web (first said) (web))]
        [(and (= (length said) 2) (equal? (first said) "now")) (pages-of-now (web) (second said))]
        [else (eprintf "usage: racket web/main.rkt write|check|now DIR\n") (exit 2)]))
