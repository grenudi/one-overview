#lang racket/base
;; Rows as tad answers them become a web; a row that lacks a fact is refused, and so is a name without a row.
(require rackunit "../model/web.rkt" "../sources/tad.rkt")

(define (thing-row id)
  (hasheq 'id id 'name id 'line "a line" 'sort "tool" 'nature "place" 'note "" 'home "https://github.com/us/it" 'site ""))
(define kinds (list (hasheq 'id "runs" 'says "runs" 'means "Starts it.")))
(define relation-row (hasheq 'from "a" 'kind "runs" 'to "b"))
(define (member-row thing own) (hasheq 'id "g" 'title "G" 'line "The g." 'thing thing 'own own))
(define rows (list (thing-row "a") (thing-row "b")))

(define w (rows->web kinds rows (list relation-row) (list (member-row "a" #t) (member-row "b" #f))))
(check-equal? (map thing-id (web-things w)) '("a" "b"))
(check-equal? (web-relations w) (list (relation "a" "b" (list (tie "runs" 1)))))
(check-equal? (web-clusters w) (list (cluster "g" "G" "The g." '("a") '("a" "b"))))
(check-exn #rx"a row lacks a field.*home" (lambda () (rows->web kinds (list (hash-remove (thing-row "a") 'home)) '() '())))
(check-exn #rx"not in the web" (lambda () (rows->web kinds (list (thing-row "a")) (list relation-row) '())))
