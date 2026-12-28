#lang racket/base
;; discarded-archived-fruitless-chuanqisun-tryout: tried and found of no use for us; view only, do not change, fix or build on it
;; The rows for Continuous UI's page say what the web says: everything once, on a place of its own, with counts that are
;; counts of ties, and nothing where nothing is known.
(require rackunit racket/list json "../model/web.rkt" "../layout/groups-in-columns.rkt" "../renders/continuous.rkt" "samples.rkt")

(define rows
  (string->jsexpr (continuous-rows small #:page-of (lambda (id) (string-append "https://pages.example/" id)) #:now "https://now.example/")))
(define (row-of id) (findf (lambda (t) (equal? (hash-ref t 'id) id)) (hash-ref rows 'things)))

(test-case "every thing once, and every tie by its kind"
  (check-equal? (sort (map (lambda (t) (hash-ref t 'id)) (hash-ref rows 'things)) string<?) (sort (map thing-id things) string<?))
  (check-equal? (hash-ref rows 'ties) '(("saw" "words" 0) ("plane" "words" 0) ("saw" "plane" 1) ("notes" "plane" 2))))

(test-case "used by, uses, all that stand on it, kinds of tie, groups its ties reach"
  (check-equal? (counts-of small "words") '(2 0 3 1 1))
  (check-equal? (counts-of small "plane") '(2 1 2 3 3))
  (check-equal? (counts-of small "trial") '(0 0 0 0 0)))

(test-case "it lies in its own group, the others it belongs to are named"
  (check-equal? (hash-ref (row-of "words") 'group) 1)
  (check-equal? (hash-ref (row-of "words") 'also) '("Tools"))
  (check-equal? (hash-ref (row-of "saw") 'also) '()))

(test-case "no thing and no title on the place of another, and all of them inside the world"
  (define (place r) (list (hash-ref r 'x) (hash-ref r 'y)))
  (define places (map place (append (hash-ref rows 'things) (hash-ref rows 'groups))))
  (check-false (check-duplicates places))
  (for ([p (in-list places)] #:when #t [at (in-list p)] [most (in-list (hash-ref rows 'world))])
    (check-true (< 0 at most))))

(test-case "the thing in the middle has the most ties, and the tour goes through every group"
  (check-equal? (hash-ref rows 'centre) "plane")
  (check-equal? (hash-ref rows 'tour) '("plane" "words" "notes")))

(test-case "columns: groups whole, the largest first, the tallest column as short as that allows"
  (define-values (slots height) (in-columns '(2 5 1) 2))
  (check-equal? slots (list (slot 1 0) (slot 0 0) (slot 1 3)))
  (check-equal? height 6))
