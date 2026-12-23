#lang racket/base
;; The judgements of the map, unchanged, asked of one program's modules. In: lines of JSON from module-ties. Out: for each version
;; of the program how many modules and ties it has, and each circle with its modules.
;; racket judge.rkt [maker=a,b,c device=d,e,f] < ties.jsonl    with the two sides said, ties from the maker to the device are named
(require json racket/list racket/string "../../../../web/model/web.rkt" "../../../../web/judgements/judgement.rkt" "../../../../web/judgements/need-in-a-circle.rkt"
         "../../../../web/judgements/tool-on-bundle.rkt")

(define sides
  (for/hash ([a (in-vector (current-command-line-arguments))])
    (define parts (string-split a "="))
    (values (first parts) (string-split (second parts) ","))))
;; the maker is what must not need the device: the same shape as a tool that must not need a bundle
(define (sort-of module) (or (for/first ([(side modules) (in-hash sides)] #:when (member module modules)) side) "module"))
(define reading (roles '("maker") '("device") '("uses")))

(define (web-of row)
  (make-web (list (kind "uses" "uses" "It names the other in its code."))
            (for/list ([m (in-list (hash-ref row 'modules))]) (thing m m "" (sort-of m) "thing-at-rest" "" #f ""))
            (for/list ([t (in-list (hash-ref row 'ties))]) (relation (first t) (second t) (list (tie "uses" 1))))
            '()))

(for ([line (in-lines)])
  (define row (string->jsexpr line))
  (define w (web-of row))
  (define rounds
    (for/list ([f (in-list (judged (list need-in-a-circle) w reading '()))])
      (sort (remove-duplicates (append-map (lambda (r) (list (relation-from r) (relation-to r))) (sign-relations (finding-sign f)))) string<?)))
  (define reaches (append-map (lambda (f) (sign-relations (finding-sign f))) (judged (list tool-on-bundle) w reading '())))
  (printf "~a modules=~a ties=~a circles=~a~a\n" (hash-ref row 'at) (length (web-things w)) (length (web-relations w))
          (if (null? rounds) "none" (string-join (map (lambda (r) (format "[~a: ~a]" (length r) (string-join r " "))) rounds) " "))
          (if (hash-empty? sides) "" (format " maker->device=~a ~a" (length reaches) (string-join (map (lambda (r) (format "~a>~a" (relation-from r) (relation-to r))) reaches) " ")))))
