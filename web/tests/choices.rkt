#lang racket/base
;; Which pairs of layout and arrows are offered: only those whose picture says nothing untrue.
(require rackunit racket/list "../model/web.rkt" "../layout/geometry.rkt" "../layout/placed.rkt" "../layout/path.rkt"
         "../layout/scene.rkt" "../layout/choices.rkt" "samples.rkt")

(define words (measure size (lambda (_) (cons 60 18)) (lambda (_) (cons 40 14))))
(define (truthful? s)
  (define p (placed (scene-web s) (scene-boxes s) (map bubble-cluster (scene-bubbles s))))
  (define runs (map (lambda (r) (run (route-relation r) (route-path r))) (scene-routes s)))
  (and (null? (intruders p)) (null? (misleading p runs))))
(define (pairs views) (map (lambda (v) (list (view-layout v) (view-router v))) views))

(define views (views-of small words))

(test-case "every view offered is truthful, and says how many links cross"
  (check-true (pair? views))
  (for ([v (in-list views)]) (check-true (truthful? (view-scene v)) (format "~a ~a" (view-layout v) (view-router v)))))

(test-case "the layouts and arrows offered are among those there are"
  (for ([v (in-list views)])
    (check-not-false (member (view-layout v) (map choice-id layouts)))
    (check-not-false (member (view-router v) (map choice-id routers))))
  (check-equal? (remove-duplicates (map (lambda (v) (view-layout v)) views)) '("web" "web-high" "layers" "columns" "flat")))

(test-case "the flat layout comes with its own way of running links, and no other layout has it"
  (check-equal? (filter (lambda (p) (equal? (first p) "flat")) (pairs views)) '(("flat" "upright")))
  (check-equal? (filter (lambda (p) (equal? (second p) "upright")) (pairs views)) '(("flat" "upright")))
  (check-equal? (map view-unfit (filter (lambda (v) (equal? (view-layout v) "flat")) views)) '(())))

(test-case "what does not apply is not offered: columns for a web without groups"
  (check-false (member "columns" (map first (pairs (views-of line-of-three words))))))

(test-case "the same web gives the same views"
  (check-equal? (pairs (views-of small words)) (pairs views))
  (check-equal? (map view-crossings (views-of small words)) (map view-crossings views)))

(test-case "the one picture for a page that cannot switch is truthful, high or wide"
  (for ([page (in-list '(high wide))]) (check-true (truthful? (picture-scene small words page)))))
