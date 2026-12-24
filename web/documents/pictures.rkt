#lang racket/base
;; Which pictures there are: what is shown, at which level of detail, and whether each link speaks. It draws nothing itself.
;; A page that cannot switch gets one picture; the page to click gets the parts of one and, for every pair of layout and
;; arrows that may be shown, where each part stands.
(require racket/contract/base racket/list
         "../model/web.rkt" "../views/levels.rkt" "../layout/scene.rkt" "../layout/choices.rkt" "../renders/svg.rkt")
(provide (contract-out
          [picture-of-groups (-> web? string?)]
          [picture-of-everything (-> web? string?)]
          [picture-around-group (-> web? string? string?)]
          [picture-around-thing (-> web? string? string?)]
          [picture-of-findings (-> web? web? (listof relation?) string?)]
          [to-choose (-> string? web? web? #:against (listof relation?) (values string? (listof hash?)))]))

(define (cluster-ids w) (map cluster-id (web-clusters w)))

;; whole: the web the shown one is part of, so that a group's colour is the same in every picture of it.
(define (drawn name whole shown page #:say-links? [say-links? #t] #:against [against '()])
  (scene->svg (picture-scene shown (sizes shown #:say-links? say-links?) page) #:name name #:clusters (cluster-ids whole) #:against against))

(define (picture-of-groups w) (drawn "groups" w (as-clusters w) 'high))
(define (picture-of-everything w) (drawn "everything" w w 'wide #:say-links? #f))
(define (picture-around-group w id) (drawn (string-append "group-" id) w (around-cluster w id) 'high))
(define (picture-around-thing w id) (drawn (string-append "thing-" id) w (around-thing w id) 'high))

(define (picture-of-findings whole shown against) (drawn "judgements" whole shown 'wide #:against against))

;; The picture whose parts a page moves, and the views it can move them to. The picture is the view with the most circles:
;; a view with fewer only hides some.
(define (to-choose name whole shown #:against against)
  (define views (views-of shown (sizes shown #:say-links? #t)))
  (when (null? views)
    (raise-arguments-error 'to-choose "no layout and arrows draw this without saying something untrue" "picture" name))
  (define fullest (argmax (lambda (v) (length (scene-bubbles (view-scene v)))) views))
  (values (scene->svg (view-scene fullest) #:name name #:clusters (cluster-ids whole) #:key? #f #:against against)
          (for/list ([v (in-list views)])
            (hasheq 'layout (view-layout v) 'router (view-router v)
                    ;; flat shows no groups: it is an instrument to pick up, not what a page opens with
                    'asked (equal? (view-layout v) "flat") 'crossings (view-crossings v)
                    'unfit (for/list ([r (in-list (web-relations shown))] [i (in-naturals)] #:when (member r (view-unfit v))) i)
                    'atLeast (view-at-least v)
                    'places (scene->places (view-scene v))))))
