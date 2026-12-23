#lang racket/base
;; The layouts and the ways of running links there are, and which pairs of them may be shown for a web: those whose picture
;; says nothing untrue. A new layout or router is a module of its own and a line here.
(require racket/contract/base racket/list "../model/web.rkt" "placed.rkt" "path.rkt" "scene.rkt"
         "sprung.rkt" "layers.rkt" "columns.rkt" "curved.rkt" "straight.rkt" "lanes.rkt")
(provide (contract-out
          [struct choice ([id string?] [title string?] [means string?])]
          [layouts (listof choice?)]
          [routers (listof choice?)]
          [struct view ([layout string?] [router string?] [scene scene?] [crossings exact-nonnegative-integer?])]
          [views-of (-> web? measure? (listof view?))]
          [picture-scene (-> web? measure? (or/c 'high 'wide) scene?)]))

;; title: what a reader picks. Two layouts of one title are the same idea for a wide window and for a high one.
(struct choice (id title means) #:transparent)
(define layouts
  (list (choice "web" "a web" "What is tied stands near, and circles hold the groups.")
        (choice "web-high" "a web" "What is tied stands near, and circles hold the groups.")
        (choice "layers" "layers" "Each thing stands above what it uses.")
        (choice "columns" "columns" "A column for each group, and in it each thing above what it uses.")))
(define routers
  (list (choice "curved" "curved" "Each link swings around what it is not about.")
        (choice "straight" "straight" "Each link is one straight line.")
        (choice "lanes" "in lanes" "Links run only across and down, side by side.")))

(define layout-named (hash "web" (sprung 1.6 110) "web-high" (sprung 0.75 115) "layers" layers "columns" columns))
(define router-named (hash "curved" curved "straight" straight "lanes" lanes))

(struct view (layout router scene crossings) #:transparent)

(define (views-of w sizes)
  (for*/list ([layout (in-list (map choice-id layouts))]
              [p (in-value ((hash-ref layout-named layout) w (measure-thing sizes)))]
              #:when (and p (null? (intruders p)))
              [router (in-list (map choice-id routers))]
              [runs (in-value ((hash-ref router-named router) p))]
              #:when (null? (misleading p runs)))
    (view layout router (compose-scene p runs sizes) (crossings p runs))))

;; The one picture for a page that cannot switch: a web with curved links, for a high page or a wide one.
(define (picture-scene w sizes page)
  (define p ((hash-ref layout-named (if (eq? page 'high) "web-high" "web")) w (measure-thing sizes)))
  (compose-scene p (curved p) sizes))
