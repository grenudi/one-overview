#lang racket/base
;; The layouts and the ways of running links there are, and which pairs of them may be shown for a web: those whose picture
;; says nothing untrue. A new layout or router is a module of its own and a line here.
(require racket/contract/base racket/list "../model/web.rkt" "placed.rkt" "path.rkt" "scene.rkt" "side-by-side.rkt"
         "sprung.rkt" "layers.rkt" "columns.rkt" "flat.rkt" "curved.rkt" "straight.rkt" "lanes.rkt")
(provide (contract-out
          [struct choice ([id string?] [title string?] [means string?] [does procedure?])]
          [layouts (listof choice?)]
          [routers (listof choice?)]
          [struct view ([layout string?] [router string?] [scene scene?] [crossings exact-nonnegative-integer?]
                        [unfit (listof relation?)] [at-least exact-nonnegative-integer?])]
          [views-of (-> web? measure? (listof view?))]
          [picture-scene (-> web? measure? (or/c 'high 'wide) scene?)]))

;; title: what a reader picks. Two layouts of one title are the same idea for a wide window and for a high one. does: the
;; layout, or the way of running links, itself.
(struct choice (id title means does) #:transparent)
(define a-web "What is tied stands near, and circles hold the groups.")
(define layouts
  (list (choice "web" "a web" a-web (sprung 1.6 110))
        (choice "web-high" "a web" a-web (sprung 0.75 115))
        (choice "layers" "layers" "Each thing stands above what its arrows point to." layers)
        (choice "columns" "columns" "A column for each group, in it each thing above what its arrows point to. A thing of two groups stands in its first." columns)
        (choice "flat" "flat" "No two links cross. Where that cannot be, the fewest that stand in the way are laid over the rest and marked." flat)))
(define routers
  (list (choice "curved" "curved" "Each link swings around what it is not about." curved)
        (choice "straight" "straight" "Each link is one straight line." straight)
        (choice "lanes" "in lanes" "Links run only across and down, side by side." lanes)
        (choice "upright" "upright" "Each link has a line of its own, that nothing crosses." as-laid)))

;; unfit: the relations that cross others in a layout that lets none cross, because they cannot do else.
;; at-least: how many surely cannot.
(struct view (layout router scene crossings unfit at-least) #:transparent)
;; A layout that brings its own runs is shown with these; the others with every way of running links that applies.
(define (routers-for p) (filter (lambda (r) (eq? (laid? p) (eq? (choice-does r) as-laid))) routers))

(define (views-of w sizes) (append* (side-by-side (lambda (layout) (views-in layout w sizes)) layouts)))

(define (views-in layout w sizes)
  (for*/list ([p (in-value ((choice-does layout) w (measure-thing sizes)))]
              #:when (and p (null? (intruders p)))
              [router (in-list (routers-for p))]
              [runs (in-value ((choice-does router) p))]
              #:when (null? (misleading p runs)))
    (view (choice-id layout) (choice-id router) (compose-scene p runs sizes) (crossings p runs)
          (if (laid? p) (laid-unfit p) '()) (if (laid? p) (laid-at-least p) 0))))

;; The one picture for a page that cannot switch: a web, for a high page or a wide one. Its links are curved, and in lanes
;; where a curve would run over a third thing.
(define (picture-scene w sizes page)
  (define id (if (eq? page 'high) "web-high" "web"))
  (define p ((choice-does (findf (lambda (l) (equal? (choice-id l) id)) layouts)) w (measure-thing sizes)))
  (define round (curved p))
  (compose-scene p (if (null? (misleading p round)) round (lanes p)) sizes))
