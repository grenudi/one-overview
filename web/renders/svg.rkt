#lang racket/base
;; A scene as one SVG picture, standing alone: no script, no font, no other file. Its colours follow a reader's light or
;; dark page. Every part carries what it is (data-thing, data-kind, data-cluster), so that a page can work with it.
(require racket/contract/base racket/list racket/math racket/string xml
         "../model/web.rkt" "../layout/geometry.rkt" "../layout/scene.rkt")
(provide (contract-out
          [sizes (-> #:say-links? boolean? measure?)]
          [scene->svg (-> scene? #:name string? #:kinds (listof string?) #:clusters (listof string?) string?)]))

;; How large this renderer writes: 13 px letters in the boxes, 14 bold for a cluster's name, 11 on the links.
(define (sizes #:say-links? say-links?)
  (define (wide letters text room) (+ room (exact-ceiling (* letters (string-length text)))))
  (measure (lambda (t) (cons (wide 7.4 (thing-name t) 22) 30))
           (lambda (c) (cons (wide 8.2 (cluster-title c) 6) 18))
           (lambda (r) (and say-links? (cons (wide 6.0 (words-of r) 6) 14)))))

(define (words-of r) (string-append (relation-says r) (if (> (relation-count r) 1) (format " ×~a" (relation-count r)) "")))

(define cluster-colours '("#2f81f7" "#d29922" "#db6d28" "#a371f7" "#3fb950" "#1f9e9e" "#8b949e" "#db61a2" "#f85149"))
(define kind-colours '("#768390" "#2f81f7" "#db6d28" "#3fb950" "#a371f7"))
(define kind-dashes '("none" "7 4" "10 3 2 3" "2 4" "4 4"))
(define (nth-of choices all one) (list-ref choices (modulo (or (index-of all one) 0) (length choices))))

(define style #<<CSS
svg{font:13px system-ui,sans-serif}
.thing path,.thing rect{fill:#fff;stroke:#57606a;stroke-width:1.3}
.thing text{fill:#1f2328;text-anchor:middle;dominant-baseline:central}
.link path{fill:none;stroke-width:1.5;opacity:.8}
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

;; name: tells this picture's arrowheads from another's on the same page. kinds and clusters: all there are, in order, so that
;; a colour means the same in every picture made of one web.
(define (scene->svg s #:name name #:kinds kinds #:clusters clusters)
  (define relations (web-relations (scene-web s)))
  (define shown (filter (lambda (k) (memf (lambda (r) (equal? (relation-kind r) k)) relations)) kinds))
  (define-values (left top right bottom) (edges-of s))
  (define legend-top (+ bottom 18))
  (define width (- right left))
  (define height (+ (- legend-top top) (* 20 (length shown)) 4))
  (define (cluster-colour b) (nth-of cluster-colours clusters (cluster-id (bubble-cluster b))))
  (define (kind-look k) (look k (string-append name "-to-" k) (nth-of kind-colours kinds k) (nth-of kind-dashes kinds k)))
  (xexpr->string
   `(svg ((xmlns "http://www.w3.org/2000/svg") (viewBox ,(numbers left top width height)) (width ,(number width)) (height ,(number height)) (role "img"))
         (style () ,style)
         (defs () ,@(map (lambda (k) (arrow-head (kind-look k))) shown))
         ,@(map (lambda (b) (bubble-shape b (cluster-colour b))) (scene-bubbles s))
         ,@(map (lambda (r) (link r (kind-look (relation-kind (route-relation r))))) (scene-routes s))
         ,@(map (lambda (t) (node t (hash-ref (scene-boxes s) (thing-id t)))) (web-things (scene-web s)))
         ,@(map (lambda (b) (bubble-name-text b (cluster-colour b))) (scene-bubbles s))
         ,@(for/list ([k (in-list shown)] [i (in-naturals)])
             (define says (relation-says (findf (lambda (r) (equal? (relation-kind r) k)) relations)))
             (legend-line (kind-look k) says (+ left 14) (+ legend-top (* 20 i)))))))

;; How a kind of relation is drawn.
(struct look (kind arrow colour dashes))

(define (edges-of s)
  (define points
    (append (append-map corners (hash-values (scene-boxes s)))
            (append-map bubble-outline (scene-bubbles s))))
  (define names (map bubble-name (scene-bubbles s)))
  (define all (append points (append-map corners names) (if (null? points) (list (point 0 0)) (list))))
  (define room (+ cluster-room 8))
  (values (- (apply min (map point-x all)) room) (- (apply min (map point-y all)) room)
          (+ (apply max (map point-x all)) room) (+ (apply max (map point-y all)) room)))

(define (number v)
  (define tenth (/ (round (* 10 (exact->inexact v))) 10))
  (number->string (if (integer? tenth) (exact-round tenth) tenth)))
(define (numbers . vs) (string-join (map number vs) " "))
(define (at p) (numbers (point-x p) (point-y p)))

;; A cluster is its hull with a round pen of the same colour: overlapping clusters show through each other.
(define (bubble-shape b colour)
  `(g ((class "cluster") (data-cluster ,(cluster-id (bubble-cluster b))) (opacity ".16"))
      (path ((d ,(string-append "M" (string-join (map at (bubble-outline b)) "L") "Z"))
             (fill ,colour) (stroke ,colour) (stroke-width ,(number (* 2 cluster-room))) (stroke-linejoin "round")))))

(define (bubble-name-text b colour)
  `(text ((class "name") (fill ,colour) (x ,(number (point-x (box-at-middle (bubble-name b))))) (y ,(number (point-y (box-at-middle (bubble-name b)))))) ,(cluster-title (bubble-cluster b))))

(define (node t b)
  (define-values (w h) (values (box-at-width b) (box-at-height b)))
  (define-values (x y) (values (point-x (box-at-middle b)) (point-y (box-at-middle b))))
  `(g ((class "thing") (data-thing ,(thing-id t)))
      (title () ,(string-append (thing-name t) ": " (thing-line t)))
      ,(outline-of (thing-nature t) (- x (/ w 2)) (- y (/ h 2)) w h)
      (text ((x ,(number x)) (y ,(number y))) ,(thing-name t))))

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

(define (link r how)
  (define one (route-relation r))
  `(g ((class "link") (data-kind ,(relation-kind one)) (data-from ,(relation-from one)) (data-to ,(relation-to one)))
      (title () ,(string-join (list (relation-from one) (words-of one) (relation-to one)) " "))
      ,(line (string-append "M" (at (route-from r)) "Q" (at (route-bend r)) " " (at (route-to r))) how)
      ,@(if (route-words r)
            `((text ((class "says") (x ,(number (point-x (route-words r)))) (y ,(number (point-y (route-words r))))) ,(words-of one)))
            '())))

(define (line d how)
  `(path ((d ,d) (stroke ,(look-colour how)) (stroke-dasharray ,(look-dashes how)) (marker-end ,(format "url(#~a)" (look-arrow how))))))

(define (arrow-head how)
  `(marker ((id ,(look-arrow how)) (viewBox "0 0 8 8") (refX "7") (refY "4") (markerWidth "7") (markerHeight "7") (orient "auto"))
           (path ((d "M0 0L8 4L0 8Z") (fill ,(look-colour how)) (stroke "none")))))

(define (legend-line how says x y)
  `(g ((class "link key") (data-kind ,(look-kind how)))
      ,(line (string-append "M" (numbers x y) "L" (numbers (+ x 44) y)) how)
      (text ((class "legend") (x ,(number (+ x 54))) (y ,(number (+ y 4)))) ,says)))
