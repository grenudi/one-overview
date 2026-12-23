#lang racket/base
;; Everything a picture of a web needs to be drawn, each part in its place: a layout, the runs of its links, and where
;; the names and the words go. A renderer draws a scene and decides nothing about where. A scene that would say something
;; untrue is refused.
(require racket/contract/base racket/list "../model/web.rkt" "geometry.rkt" "placed.rkt" "path.rkt")
(provide (contract-out
          [struct scene ([web web?] [boxes (hash/c string? box-at?)] [bubbles (listof bubble?)] [routes (listof route?)])]
          [struct bubble ([cluster cluster?] [outline (listof point?)] [name box-at?])]
          [struct route ([relation relation?] [path path?] [words (or/c box-at? #f)])]
          [struct measure ([thing size-of/c] [name (-> cluster? size/c)] [words (-> relation? (or/c size/c #f))])]
          [compose-scene (-> placed? (listof run?) measure? scene?)]))

(define positive/c (and/c real? positive?))
(define size/c (cons/c positive/c positive/c))

(struct scene (web boxes bubbles routes) #:transparent)
;; outline: the hull of the members' boxes, to be drawn cluster-room further out. name: the box of the cluster's name.
(struct bubble (cluster outline name) #:transparent)
;; words: the box of what the link says, or #f when it stays silent.
(struct route (relation path words) #:transparent)
;; How large the renderer will write each thing, cluster name and link (#f: the link is not written on).
(struct measure (thing name words) #:transparent)

(define (compose-scene p runs sizes)
  (define strangers (intruders p))
  (unless (null? strangers)
    (raise-arguments-error 'compose-scene "a thing stands in a circle it does not lie in" "things and circles" strangers))
  (define run-over (misleading p runs))
  (unless (null? run-over)
    (raise-arguments-error 'compose-scene "a link runs over a thing it does not concern" "links and things" run-over))
  (define boxes (hash-values (placed-boxes p)))
  (define-values (bubbles names) (named-bubbles p (measure-name sizes) boxes))
  (scene (placed-web p) (placed-boxes p) bubbles (with-words runs (measure-words sizes) (append names boxes))))

;; A name stands above its circle or below it, where it covers least.
(define (named-bubbles p name-size boxes)
  (for/fold ([bubbles '()] [names '()] #:result (values (reverse bubbles) names)) ([c (in-list (placed-circles p))])
    (define outline (circle-outline p c))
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

;; The words slide along their link to where they cover least of the boxes, the names and the words before them.
(define (with-words runs words-size taken)
  (for/fold ([done '()] [taken taken] #:result (reverse done)) ([r (in-list runs)])
    (define size (words-size (run-relation r)))
    (define (at share) (box-at (along (run-path r) share) (car size) (cdr size)))
    (define best (and size (clearest (map at '(0.5 0.42 0.58 0.34 0.66 0.26 0.74 0.18 0.82)) taken)))
    (values (cons (route (run-relation r) (run-path r) best) done) (if best (cons best taken) taken))))
