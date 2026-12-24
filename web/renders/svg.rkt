#lang racket/base
;; A scene as one SVG picture, standing alone: no script, no font, no other file. Its colours follow a reader's light or
;; dark page. Every part carries what it is (data-thing, data-kind, data-cluster), so that a page can work with it.
(require racket/contract/base racket/list racket/math racket/string json xml
         "../model/web.rkt" "../layout/geometry.rkt" "../layout/placed.rkt" "../layout/path.rkt" "../layout/scene.rkt")
(provide (contract-out
          [sizes (-> web? #:say-links? boolean? measure?)]
          [scene->svg (->* (scene? #:name string? #:clusters (listof string?)) (#:key? boolean? #:against (listof relation?) #:unfit (listof relation?)) string?)]
          [scene->places (-> scene? jsexpr?)]))

;; How large this renderer writes: 13 px letters in the boxes, 14 bold for a cluster's name, 11 on the links.
(define (sizes w #:say-links? say-links?)
  (define (wide letters text room) (+ room (exact-ceiling (* letters (string-length text)))))
  (measure (lambda (t) (cons (wide 7.4 (label-of t) 22) 30))
           (lambda (c) (cons (wide 8.2 (cluster-title c) 6) 18))
           (lambda (r)
             (define lines (words-of w r))
             (and say-links? (cons (apply max (map (lambda (line) (wide 6.0 line 6)) lines)) (* line-height (length lines)))))))

(define line-height 14)
;; What a link says, a line for each tie: "runs ×2".
(define (words-of w r)
  (for/list ([t (in-list (relation-ties r))])
    (string-append (kind-says (web-kind w (tie-kind t))) (if (> (tie-count t) 1) (format " ×~a" (tie-count t)) ""))))
;; A thing's name, and how it stands when that is worth saying.
(define (label-of t) (if (string=? (thing-note t) "") (thing-name t) (format "~a (~a)" (thing-name t) (thing-note t))))

(define cluster-colours '("#2f81f7" "#d29922" "#db6d28" "#a371f7" "#3fb950" "#1f9e9e" "#8b949e" "#db61a2" "#f85149"))
(define kind-colours '("#768390" "#a371f7" "#2f81f7" "#1f9e9e" "#db6d28" "#3fb950" "#9a6700" "#db61a2"))
(define kind-dashes '("none" "14 4" "7 4" "9 3 2 3" "4 2" "2 4" "12 3" "1 5"))
(define (nth-of choices all one) (list-ref choices (modulo (or (index-of all one) 0) (length choices))))
;; Two kinds that look alike would say something untrue: a ninth needs a look of its own here.
(define (own-look choices kinds k)
  (when (> (length kinds) (length choices)) (raise-arguments-error 'scene->svg "more kinds of link than looks for them" "kinds" kinds))
  (nth-of choices kinds k))

(define style #<<CSS
svg{font:13px system-ui,sans-serif}
.thing path,.thing rect{fill:#fff;stroke:#57606a;stroke-width:1.3}
.thing text{fill:#1f2328;text-anchor:middle;dominant-baseline:central}
.noted path,.noted rect{stroke-dasharray:4 3}
.noted text{opacity:.65}
.link path{fill:none;stroke-width:1.5;opacity:.8}
.against path{stroke:#cf222e;stroke-width:3.5;opacity:1}
.unfit path{stroke:#d4a000;stroke-width:5;opacity:.6}
.says{font-size:11px;fill:#424a53;text-anchor:middle;dominant-baseline:central;paint-order:stroke;stroke:#fff;stroke-width:3px}
.name{font-size:14px;font-weight:600;text-anchor:middle;dominant-baseline:central;paint-order:stroke;stroke:#fff;stroke-width:3px}
.legend{font-size:12px;fill:#424a53}
@media (prefers-color-scheme:dark){
.thing path,.thing rect{fill:#161b22;stroke:#8b949e}
.thing text{fill:#e6edf3}
.says{fill:#c9d1d9;stroke:#0d1117}
.name{stroke:#0d1117}
.legend{fill:#c9d1d9}}
CSS
  )

;; key?: whether to say below the picture what each kind of link looks like.
;; name: tells this picture's arrowheads from another's on the same page. clusters: all there are, in order, so that a
;; colour means the same in every picture made of one web, as a kind's does by its place among the web's kinds.
;; against: the relations some judgement has a finding on. unfit: those that could not be drawn without crossing others.
(define (scene->svg s #:name name #:clusters clusters #:key? [key? #t] #:against [against '()] #:unfit [unfit '()])
  (define w (scene-web s))
  (define kinds (map kind-id (web-kinds w)))
  (define shown (remove-duplicates (map kinds-of (web-relations w))))
  (define in-order (append (filter (lambda (k) (member (list k) shown)) kinds) (if (ormap (lambda (ks) (pair? (cdr ks))) shown) '(several) '())))
  (define-values (left top right bottom) (edges-of s))
  (define marks (filter (lambda (m) (pair? (mark-relations m))) (list (mark "against" "against a principle of ours, or worth a look" against) (mark "unfit" "cannot be drawn without crossing: a weak sign" unfit))))
  (define (marked r) (apply string-append (for/list ([m (in-list marks)] #:when (member r (mark-relations m))) (string-append " " (mark-class m)))))
  (define legend-top (+ bottom 18))
  (define width (- right left))
  (define height (if key? (+ (- legend-top top) (* 20 (+ (length in-order) (length marks))) 4) (- bottom top)))
  (define (colour-of id) (nth-of cluster-colours clusters id))
  (define (cluster-colour b) (colour-of (cluster-id (bubble-cluster b))))
  (define own-colour (for*/hash ([c (in-list (web-clusters w))] [id (in-list (cluster-own c))]) (values id (colour-of (cluster-id c)))))
  (define (kind-look k)
    (if (eq? k 'several)
        (look (string-append name "-to-several") "#57606a" "none")
        (look (string-append name "-to-" k) (own-look kind-colours kinds k) (own-look kind-dashes kinds k))))
  (define (relation-look r) (kind-look (if (null? (cdr (kinds-of r))) (car (kinds-of r)) 'several)))
  (xexpr->string
   `(svg ((xmlns "http://www.w3.org/2000/svg") (viewBox ,(numbers left top width height)) (width ,(number width)) (height ,(number height)) (role "img"))
         (style () ,style)
         (defs () ,@(map (lambda (k) (arrow-head (kind-look k))) in-order))
         ,@(map (lambda (b) (bubble-shape b (cluster-colour b))) (scene-bubbles s))
         ,@(for/list ([r (in-list (scene-routes s))] [i (in-naturals)]) (link w r i (relation-look (route-relation r)) (marked (route-relation r))))
         ,@(map (lambda (t) (node t (hash-ref (scene-boxes s) (thing-id t)) (hash-ref own-colour (thing-id t) "#57606a"))) (web-things w))
         ,@(map (lambda (b) (bubble-name-text b (cluster-colour b))) (scene-bubbles s))
         ,@(for/list ([k (in-list (if key? in-order '()))] [i (in-naturals)])
             (define says (if (eq? k 'several) "in more ways than one" (kind-says (web-kind w k))))
             (legend-line (kind-look k) says (+ left 14) (+ legend-top (* 20 i))))
         ,@(for/list ([m (in-list (if key? marks '()))] [i (in-naturals (length in-order))])
             (legend-line (look "" "#57606a" "none") (mark-says m) (+ left 14) (+ legend-top (* 20 i)) (string-append " " (mark-class m)))))))

;; What sets some links apart from the rest: how, what that says, and which.
(struct mark (class says relations))

(define (kinds-of r) (map tie-kind (relation-ties r)))

;; How a kind of relation is drawn, or a link of several.
(struct look (arrow colour dashes))

(define (edges-of s)
  (define points
    (append (append-map corners (hash-values (scene-boxes s)))
            (append-map bubble-outline (scene-bubbles s))
            (append-map (lambda (r) (path-dots (route-path r))) (scene-routes s))))
  (define names (append (map bubble-name (scene-bubbles s)) (filter-map route-words (scene-routes s))))
  (define all (append points (append-map corners names) (if (null? points) (list (point 0 0)) (list))))
  (define room (+ cluster-room 8))
  (values (- (apply min (map point-x all)) room) (- (apply min (map point-y all)) room)
          (+ (apply max (map point-x all)) room) (+ (apply max (map point-y all)) room)))

(define (tenth v) (let ([t (/ (round (* 10 (exact->inexact v))) 10)]) (if (integer? t) (exact-round t) t)))
(define (number v) (number->string (tenth v)))
(define (numbers . vs) (string-join (map number vs) " "))
(define (at p) (numbers (point-x p) (point-y p)))
(define (moved-to p) (format "translate(~a)" (at p)))

;; A cluster is its hull with a round pen of the same colour: overlapping clusters show through each other.
(define (bubble-shape b colour)
  `(g ((class "cluster") (data-cluster ,(cluster-id (bubble-cluster b))) (opacity ".16"))
      (path ((d ,(outline-d b))
             (fill ,colour) (stroke ,colour) (stroke-width ,(number (* 2 cluster-room))) (stroke-linejoin "round")))))

(define (outline-d b) (string-append "M" (string-join (map at (bubble-outline b)) "L") "Z"))

(define (bubble-name-text b colour)
  `(text ((class "name") (data-name ,(cluster-id (bubble-cluster b))) (fill ,colour) (transform ,(moved-to (box-at-middle (bubble-name b))))) ,(cluster-title (bubble-cluster b))))

;; A thing is drawn around its own middle and then moved there. --own: its group's colour, for a page that draws no circles.
(define (node t b own)
  (define-values (w h) (values (box-at-width b) (box-at-height b)))
  `(g ((class ,(if (string=? (thing-note t) "") "thing" "thing noted")) (data-thing ,(thing-id t)) (style ,(string-append "--own:" own)) (transform ,(moved-to (box-at-middle b))))
      (title () ,(string-append (thing-name t) ": " (if (string=? (thing-line t) "") (thing-sort t) (thing-line t))))
      ,(outline-of (thing-nature t) (/ w -2) (/ h -2) w h)
      (text () ,(label-of t))))

;; The shape says the thing's nature: a place is a drum, a wish written down is round, something observed is slanted.
(define (outline-of nature x y w h)
  (define (rect round) `(rect ((x ,(number x)) (y ,(number y)) (width ,(number w)) (height ,(number h)) (rx ,(number round)))))
  (define-values (right low middle) (values (+ x w) (+ y h) (+ x (/ w 2))))
  (case nature
    [("place")
     (define rim (+ y 4))
     (define foot (- low 4))
     `(path ((d ,(string-append "M" (numbers x rim) "L" (numbers x foot) "Q" (numbers middle (+ low 4) right foot) "L" (numbers right rim)
                                "Q" (numbers middle (- y 4) x rim) "Q" (numbers middle (+ y 12) right rim)))))]
    [("evidence")
     `(path ((d ,(string-append "M" (numbers (+ x 5) y) "L" (numbers (+ right 3) y) "L" (numbers (- right 5) low) "L" (numbers (- x 3) low) "Z"))))]
    [("intent") (rect (/ h 2))]
    [("cluster") (rect 10)]
    [else (rect 3)]))

(define (link w r nth how marked)
  (define one (route-relation r))
  (define lines (words-of w one))
  `(g ((class ,(string-append "link" marked)) (data-link ,(number->string nth)) (data-kind ,(string-join (kinds-of one) " ")) (data-from ,(relation-from one)) (data-to ,(relation-to one)))
      (title () ,(string-join (list (relation-from one) (string-join lines ", ") (relation-to one)) " "))
      ,(line (path-d (route-path r)) how)
      ,@(if (route-words r)
            `((g ((class "words") (transform ,(moved-to (box-at-middle (route-words r))))) ,@(map written lines (line-places (length lines)))))
            '())))

(define (path-d p)
  (if (curve? p)
      (string-append "M" (at (curve-from p)) "Q" (at (curve-bend p)) " " (at (curve-to p)))
      (string-append "M" (string-join (map at (bent-points p)) "L"))))

(define (written line y) `(text ((class "says") (y ,(number y))) ,line))
;; The heights of n lines around the middle of them all.
(define (line-places n) (for/list ([i (in-range n)]) (* line-height (- i (/ (sub1 n) 2)))))

(define (line d how)
  `(path ((d ,d) (stroke ,(look-colour how)) (stroke-dasharray ,(look-dashes how)) (marker-end ,(format "url(#~a)" (look-arrow how))))))

(define (arrow-head how)
  `(marker ((id ,(look-arrow how)) (viewBox "0 0 8 8") (refX "7") (refY "4") (markerUnits "userSpaceOnUse") (markerWidth "10.5") (markerHeight "10.5") (orient "auto"))
           (path ((d "M0 0L8 4L0 8Z") (fill ,(look-colour how)) (stroke "none")))))

(define (legend-line how says x y [marked ""])
  `(g ((class ,(string-append "link key" marked)))
      ,(line (string-append "M" (numbers x y) "L" (numbers (+ x 44) y)) how)
      (text ((class "legend") (x ,(number (+ x 54))) (y ,(number (+ y 4)))) ,says)))

;; Where everything of a scene stands, in the words the picture is written in: a page that holds a picture of the same web
;; can move its parts there. Links are named by their place among the web's relations.
(define (scene->places s)
  (define-values (left top right bottom) (edges-of s))
  (define (spot p) (list (tenth (point-x p)) (tenth (point-y p))))
  (hasheq 'box (map tenth (list left top (- right left) (- bottom top)))
          'things (for/hasheq ([(id b) (in-hash (scene-boxes s))]) (values (string->symbol id) (spot (box-at-middle b))))
          'circles (for/hasheq ([b (in-list (scene-bubbles s))])
                     (values (string->symbol (cluster-id (bubble-cluster b))) (hasheq 'd (outline-d b) 'name (spot (box-at-middle (bubble-name b))))))
          'links (for/list ([r (in-list (scene-routes s))])
                   (hasheq 'd (path-d (route-path r)) 'words (if (route-words r) (spot (box-at-middle (route-words r))) (json-null))))))
