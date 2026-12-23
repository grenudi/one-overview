#lang racket/base
;; Everything a picture of a web needs to be drawn, each part in its place: the things' boxes, the clusters' outlines and
;; names, the links' curves and words. A renderer draws a scene and decides nothing about where.
(require racket/contract/base racket/list "../model/web.rkt" "geometry.rkt" "spring.rkt")
(provide (contract-out
          [struct scene ([web web?] [boxes (hash/c string? box-at?)] [bubbles (listof bubble?)] [routes (listof route?)])]
          [struct bubble ([cluster cluster?] [outline (listof point?)] [name box-at?])]
          [struct route ([relation relation?] [from point?] [bend point?] [to point?] [words (or/c point? #f)])]
          [struct measure ([thing (-> thing? size/c)] [name (-> cluster? size/c)] [words (-> relation? (or/c size/c #f))])]
          [cluster-room exact-positive-integer?]
          [misleading (-> scene? (listof (cons/c relation? string?)))]
          [place-words (-> placed? measure? scene?)]
          [compose-scene (-> web? measure? (or/c 'groups 'groups-wide 'near 'everything) scene?)]))

(define positive/c (and/c real? positive?))
(define size/c (cons/c positive/c positive/c))

(struct scene (web boxes bubbles routes) #:transparent)
;; outline: the hull of the members' boxes, to be drawn cluster-room further out. name: the box of the cluster's name.
(struct bubble (cluster outline name) #:transparent)
;; A curve from one box to another, drawn towards bend. words: the middle of what it says, or #f when it stays silent.
(struct route (relation from bend to words) #:transparent)
;; How large the renderer will write each thing, cluster name and link (#f: the link is not written on).
(struct measure (thing name words) #:transparent)

;; How much wider than high a picture is, and how far apart its things begin, at each level of detail: the groups and what
;; is near one thing or group are read on a phone too, so they stand rather high; everything needs a wide screen.
(define distances (hash 'groups-wide '(2.1 150) 'groups '(0.9 170) 'near '(0.7 105) 'everything '(1.5 95)))

;; The things stand as close as they can, and then wider, until no thing stands in a circle not its own and no link misleads.
;; A link may mislead where nothing better is found; a circle may not hold a stranger, so then there is no picture.
(define wider '(1 1.3 1.6 1.9 2.4))
(define (compose-scene w sizes detail)
  (define-values (shape apart) (apply values (hash-ref distances detail)))
  (let try ([left wider] [best #f] [best-count +inf.0])
    (define p (lay-out w (measure-thing sizes) #:shape shape #:apart (* (car left) apart)))
    (define s (if (and (pair? (intruders p)) (or best (pair? (cdr left)))) #f (place-words p sizes)))
    (define count (if s (length (misleading s)) +inf.0))
    (define-values (better better-count) (if (< count best-count) (values s count) (values best best-count)))
    (if (or (eqv? better-count 0) (null? (cdr left))) better (try (cdr left) better better-count))))

;; The names and links of a layout already made. A layout in which a thing stands in a circle it does not lie in is refused:
;; its picture would say something untrue.
(define (place-words p sizes)
  (define strangers (intruders p))
  (unless (null? strangers)
    (raise-arguments-error 'place-words "a thing stands in a circle it does not lie in" "things and circles" strangers))
  (define boxes (hash-values (placed-boxes p)))
  (define-values (bubbles names) (named-bubbles p (measure-name sizes) boxes))
  (scene (placed-web p) (placed-boxes p) bubbles (routes p (measure-words sizes) (append names boxes))))

;; A name stands above its cluster or below it, where it covers least.
(define (named-bubbles p name-size boxes)
  (for/fold ([bubbles '()] [names '()] #:result (values (reverse bubbles) names)) ([c (in-list (web-clusters (placed-web p)))])
    (define outline (cluster-outline p c))
    (define size (name-size c))
    (define away (+ cluster-room 10))
    (define middle (point-y (mean outline)))
    ;; above a corner of its upper half, or below one of its lower half; the highest corner first
    (define places
      (for/list ([corner (in-list (sort outline < #:key point-y))])
        (define y ((if (< (point-y corner) middle) - +) (point-y corner) away))
        (box-at (point (point-x corner) y) (car size) (cdr size))))
    (define best (clearest places (append names boxes)))
    (values (cons (bubble c outline best) bubbles) (cons best names))))

;; The words slide along their curve to where they cover least of the boxes, the names and the words before them.
(define (routes p words-size taken)
  (define curves
    (append* (for/list ([same (in-list (group-by ends (web-relations (placed-web p))))]) (curves-between p same))))
  (for/fold ([done '()] [taken taken] #:result (reverse done)) ([c (in-list curves)])
    (define size (words-size (route-relation c)))
    (cond
      [size
       (define (at share) (box-at (along c share) (car size) (cdr size)))
       (define best (clearest (map at '(0.5 0.42 0.58 0.34 0.66 0.26 0.74 0.18 0.82)) taken))
       (values (cons (struct-copy route c [words (box-at-middle best)]) done) (cons best taken))]
      [else (values (cons c done) taken)])))

(define (ends r) (sort (list (relation-from r) (relation-to r)) string<?))

;; The links between the same two things, each bent its own way: as little as it can be without running over a third
;; thing, which would then seem to be what the link is about.
(define bends '(0.10 -0.10 0.24 -0.24 0.38 -0.38 0.54 -0.54 0.72 -0.72 0.95 -0.95))
(define (curves-between p same)
  (for/fold ([done '()] [left bends] #:result (reverse done)) ([r (in-list same)])
    (define choices (if (null? left) bends left))
    (define best (argmin (lambda (share) (length (run-over p (curve p r share)))) choices))
    (values (cons (curve p r best) done) (remv best choices))))

;; share: how far the curve swings out, as a share of its length, to one side of the line between its ends or the other.
(define (curve p r share)
  (define-values (a b) (values (hash-ref (placed-boxes p) (relation-from r)) (hash-ref (placed-boxes p) (relation-to r))))
  (define-values (m n) (values (box-at-middle a) (box-at-middle b)))
  (define side (if (string<? (relation-from r) (relation-to r)) share (- share)))
  (define bend
    (point (+ (/ (+ (point-x m) (point-x n)) 2) (* side (- (point-y m) (point-y n))))
           (+ (/ (+ (point-y m) (point-y n)) 2) (* side (- (point-x n) (point-x m))))))
  (route r (edge-point a bend) bend (edge-point b bend) #f))

;; The things a curve runs over that are not its own ends.
(define (run-over p c)
  (define own (ends (route-relation c)))
  (define pen (for/list ([i (in-range 1 40)]) (box-at (along c (/ i 40)) 4 4)))
  (for/list ([(id box) (in-hash (placed-boxes p))]
             #:unless (member id own)
             #:when (ormap (lambda (dot) (positive? (overlap dot box))) pen))
    id))

;; Every link that runs over a thing it does not concern, with that thing.
(define (misleading s)
  (define p (placed (scene-web s) (scene-boxes s)))
  (for*/list ([c (in-list (scene-routes s))] [id (in-list (run-over p c))]) (cons (route-relation c) id)))

;; The point a share of the way along the curve.
(define (along c t)
  (define (at side)
    (+ (* (- 1 t) (- 1 t) (side (route-from c))) (* 2 t (- 1 t) (side (route-bend c))) (* t t (side (route-to c)))))
  (point (at point-x) (at point-y)))
