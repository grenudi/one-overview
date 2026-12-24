#lang racket/base
;; Flat: no two links cross, and none runs over a thing. Where the web cannot be drawn so, the fewest links are left out of the
;; drawing, laid over it afterwards in lanes, and named, so that a picture can show them apart. What is used most stands
;; lowest. No circles: things of one group need not lie together.
(require racket/contract/base racket/list
         "../model/web.rkt" "../graph/links.rkt" "../graph/unfit.rkt" "../graph/joined.rkt" "../graph/bars.rkt"
         "geometry.rkt" "placed.rkt" "path.rkt" "lanes.rkt")
(provide (contract-out
          [struct (laid placed) ([web web?] [boxes (hash/c string? box-at?)] [circles (listof cluster?)]
                                 [runs (listof run?)] [unfit (listof relation?)] [at-least exact-nonnegative-integer?])]
          [flat (-> web? size-of/c laid?)]
          [as-laid (-> placed? (or/c #f (listof run?)))]))

;; A layout that comes with its own runs. unfit: the relations that cross others because they cannot do else. at-least: how many
;; surely cannot; it is less than were left out where the web is too thick to find the fewest.
(struct laid placed (runs unfit at-least) #:transparent)
(define (as-laid p) (and (laid? p) (laid-runs p)))

(define apart 24)       ; between two links that stand side by side, and beside a thing
(define helper-room 6)
(define between-levels 92)
(define slope 22)       ; how high above and below a thing its links gather
(define per-row 6)      ; things without links, in rows below

(define (flat w size-of)
  (define size (for/hash ([t (in-list (web-things w))]) (values (thing-id t) (size-of t))))
  (define relations (web-relations w))
  (define (link-of r) (link (relation-from r) (relation-to r)))
  (define links (remove-duplicates (map link-of relations)))
  (define-values (left-out at-least) (nearly-unfit links))
  (define fitting (remove* left-out links))
  (define side-by-side (for/fold ([n (hash)]) ([r (in-list relations)]) (hash-update n (link-of r) add1 0)))
  (define-values (bar-of x-of)
    (if (null? fitting)
        (values (hash) (hash))
        (bars (joined fitting) (most-used fitting relations)
              #:width (lambda (id) (if (helper? id) 0 (+ apart (car (hash-ref size id)))))
              #:room (lambda (l) (if (member l fitting) (* apart (hash-ref side-by-side l)) helper-room)))))
  (define levels (level-heights bar-of))
  (define tied
    (for/hash ([(id b) (in-hash bar-of)] #:unless (helper? id))
      (define wide (car (hash-ref size id)))
      (define own (sort (for/list ([l (in-list fitting)] #:when (member id (list (car l) (cdr l)))) (hash-ref x-of l)) <))
      (define middle (list-ref own (quotient (length own) 2)))
      (define x (max (+ (bar-from b) (/ wide 2)) (min middle (- (bar-to b) apart (/ wide 2)))))
      (values id (box-at (point x (hash-ref levels (bar-level b))) wide (cdr (hash-ref size id))))))
  (define boxes (with-the-rest tied w size))
  (define p (placed w boxes '()))
  (define-values (crossing upright) (partition (lambda (r) (member (link-of r) left-out)) relations))
  (define-values (runs _)
    (for/fold ([runs (hash)] [seen (hash)]) ([r (in-list upright)])
      (define l (link-of r))
      (define x (+ (hash-ref x-of l) (* apart (hash-ref seen l 0))))
      (values (hash-set runs r (upright-run r x p)) (hash-update seen l add1 0))))
  (define over
    (for/hash ([one (in-list (lanes (placed (make-web (web-kinds w) (web-things w) crossing '()) boxes '())))]) (values (run-relation one) one)))
  (laid w boxes '() (for/list ([r (in-list relations)]) (or (hash-ref runs r #f) (hash-ref over r))) crossing
        (if (= at-least (length left-out)) (length crossing) at-least)))

;; Of the things the links tie, the one most relations lead to, those left out of the drawing too.
(define (most-used links relations)
  (argmax (lambda (id) (count (lambda (r) (equal? id (relation-to r))) relations)) (nodes links)))

;; How high each level lies; one that holds only helping nodes takes no room.
(define (level-heights bar-of)
  (define used (sort (remove-duplicates (for/list ([(id b) (in-hash bar-of)] #:unless (helper? id)) (bar-level b))) <))
  (for/hash ([level (in-list used)] [i (in-naturals)]) (values level (* -1 between-levels i))))

;; From one thing's edge out to where the link stands, along it, and in to the other.
(define (upright-run r x p)
  (define-values (from to) (values (box-of p (relation-from r)) (box-of p (relation-to r))))
  (define up? (> (point-y (box-at-middle from)) (point-y (box-at-middle to))))
  (define (ends b towards)
    (define m (box-at-middle b))
    (define reach (- (/ (box-at-width b) 2) 6))
    (define y (+ (point-y m) (* towards (/ (box-at-height b) 2))))
    (list (point (max (- (point-x m) reach) (min x (+ (point-x m) reach))) y) (point x (+ y (* towards slope)))))
  (run r (bent (remove-duplicates (append (ends from (if up? -1 1)) (reverse (ends to (if up? 1 -1))))))))

;; The things that no fitting link ties stand in rows below the others.
(define (with-the-rest boxes w size)
  (define ids (filter (lambda (id) (not (hash-has-key? boxes id))) (map thing-id (web-things w))))
  (define left (apply min 0 (map (lambda (b) (- (point-x (box-at-middle b)) (/ (box-at-width b) 2))) (hash-values boxes))))
  (let row ([ids ids] [y between-levels] [boxes boxes])
    (define-values (now later) (split-at ids (min per-row (length ids))))
    (if (null? now)
        boxes
        (row later (+ y (/ between-levels 2))
             (for/fold ([boxes boxes] [x left] #:result boxes) ([id (in-list now)])
               (define wide (car (hash-ref size id)))
               (values (hash-set boxes id (box-at (point (+ x (/ wide 2)) y) wide (cdr (hash-ref size id)))) (+ x wide apart)))))))
