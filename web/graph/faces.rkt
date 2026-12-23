#lang racket/base
;; Whether links can be drawn flat, with no two crossing, and then the faces of such a drawing: the areas the links bound.
;; The method is Demoucron's, Malgrange's and Pertuiset's of 1964: draw one circle, then again and again the piece that has the
;; fewest areas left to lie in. A piece with none proves that there is no flat drawing.
(require racket/contract/base racket/list "links.rkt" "numbered.rkt" "blocks.rkt")
(provide (contract-out
          [flat? (-> (listof link/c) boolean?)]
          [faces (-> (and/c (listof link/c) one-block?) (or/c #f (listof (listof string?))))]))

(define (one-block? links) (= 1 (length (blocks links))))

;; Dead ends and waystations change nothing about whether links lie flat, so they go first: what is left is small, and most
;; questions end there.
(define (flat? links)
  (define-values (_ near) (numbered links))
  (bare! near)
  (for/and ([block (in-list (blocks-near near))])
    (define count (quotient (for/sum ([others (in-vector block)]) (how-many others)) 2))
    (or (< count 9) (and (not (too-many? count block)) (faces-near block) #t))))

;; Each face is the round of its nodes, all turning the same way.
(define (faces links)
  (define-values (names near) (numbered links))
  (define found (if (null? (cdr links)) (list (list 0 1)) (faces-near near)))
  (and found (for/list ([round (in-list found)]) (map (lambda (i) (vector-ref names i)) round))))

;; More links than any flat drawing of so many nodes can hold: Euler's bound.
(define (too-many? count near)
  (> count (- (* 3 (for/sum ([others (in-vector near)]) (if (eqv? 0 others) 0 1))) 6)))

;; Takes out each node that has one link, and puts a link in place of each that has two.
(define (bare! near)
  (define (untie! id other) (vector-set! near other (without (vector-ref near other) (bit id))))
  (define (tie! a b) (vector-set! near a (bitwise-ior (vector-ref near a) (bit b))))
  (let strip ([open (range (vector-length near))])
    (unless (null? open)
      (define id (car open))
      (define others (vector-ref near id))
      (cond
        [(or (eqv? 0 others) (> (how-many others) 2)) (strip (cdr open))]
        [else
         (define ends (set->list others))
         (for ([other (in-list ends)]) (untie! id other))
         (vector-set! near id 0)
         (when (pair? (cdr ends))
           (tie! (first ends) (second ends))
           (tie! (second ends) (first ends)))
         (strip (append ends (cdr open)))]))))

;; An area: the set of its nodes, and their round.
(struct area (set round))
(define (area-of round) (area (for/fold ([set 0]) ([id (in-list round)]) (bitwise-ior set (bit id))) round))

;; For a block with a circle in it.
(define (faces-near near)
  (define drawn (make-vector (vector-length near) 0))
  (define (draw! way)
    (for ([a (in-list way)] [b (in-list (cdr way))])
      (vector-set! drawn a (bitwise-ior (vector-ref drawn a) (bit b)))
      (vector-set! drawn b (bitwise-ior (vector-ref drawn b) (bit a)))))
  (define circle (a-circle near))
  (draw! (append circle (list (car circle))))
  (let go-on ([areas (list (area-of circle) (area-of (reverse circle)))] [placed (area-set (area-of circle))])
    (define pieces (pieces-left near drawn placed))
    (cond
      [(null? pieces) (map area-round areas)]
      [else
       (define-values (piece homes) (tightest pieces areas))
       (cond
         [(null? homes) #f]
         [else
          (define way (way-through piece near))
          (draw! way)
          (go-on (append (split (area-round (car homes)) way) (remq (car homes) areas))
                 (bitwise-ior placed (area-set (area-of way))))])])))

;; Some circle, found on the way down from the first node that has links.
(define (a-circle near)
  (define start (for/first ([others (in-vector near)] [id (in-naturals)] #:unless (eqv? 0 others)) id))
  (let down ([id start] [way '()])
    (define back (for/first ([w (in-list (if (pair? way) (cdr way) '()))] #:when (in-set? w (vector-ref near id))) w))
    (cond
      [back (cons id (append (takef way (lambda (w) (not (eqv? w back)))) (list back)))]
      [else
       (define next (for/first ([n (in-list (set->list (vector-ref near id)))] #:unless (and (pair? way) (eqv? n (car way)))) n))
       (down next (cons id way))])))

;; What is not drawn yet, in pieces: a link between two drawn nodes, or nodes that hang together with the drawn ones they
;; touch. feet: those drawn nodes. inner: the others, none for a link.
(struct piece (feet inner))
(define (pieces-left near drawn placed)
  (define (all-near set) (union-of (lambda (id) (vector-ref near id)) set))
  (define links
    (for*/list ([id (in-list (set->list placed))]
                [other (in-list (set->list (bitwise-and placed (without (vector-ref near id) (vector-ref drawn id)))))]
                #:when (< id other))
      (piece (bitwise-ior (bit id) (bit other)) 0)))
  (define undrawn (for/fold ([ids 0]) ([others (in-vector near)] [id (in-naturals)] #:unless (or (eqv? 0 others) (in-set? id placed))) (bitwise-ior ids (bit id))))
  (let hang ([left undrawn] [found links])
    (cond
      [(eqv? 0 left) found]
      [else
       (define inner
         (let spread ([inner (bit (lowest left))])
           (define wider (bitwise-ior inner (without (all-near inner) placed)))
           (if (= wider inner) inner (spread wider))))
       (hang (without left inner) (cons (piece (bitwise-and placed (all-near inner)) inner) found))])))

;; The piece with the fewest areas that hold all its feet, and those areas.
(define (tightest pieces areas)
  (let look ([left pieces] [best #f] [homes #f])
    (cond
      [(or (null? left) (null? (or homes '(#t)))) (values best homes)]
      [else
       (define feet (piece-feet (car left)))
       (define fit (filter (lambda (a) (eqv? 0 (without feet (area-set a)))) areas))
       (if (or (not homes) (< (length fit) (length homes))) (look (cdr left) (car left) fit) (look (cdr left) best homes))])))

;; A shortest way through a piece from its first foot to another.
(define (way-through p near)
  (define start (lowest (piece-feet p)))
  (define others (without (piece-feet p) (bit start)))
  (define (meeting id set) (bitwise-and set (vector-ref near id)))
  (if (eqv? 0 (piece-inner p))
      (list start (lowest others))
      (let walk ([open (map (lambda (n) (list n start)) (set->list (meeting start (piece-inner p))))]
                 [left (without (piece-inner p) (vector-ref near start))])
        (define way (car open))
        (define ends (meeting (car way) others))
        (define next (meeting (car way) left))
        (if (eqv? 0 ends)
            (walk (append (cdr open) (map (lambda (n) (cons n way)) (set->list next))) (without left next))
            (reverse (cons (lowest ends) way))))))

;; The round of an area cut in two by a way through it.
(define (split round way)
  (define-values (from to) (values (first way) (last way)))
  (define inside (drop-right (cdr way) 1))
  (define twice (append round round))
  (define (stretch a b) (append (takef (memv a twice) (lambda (id) (not (eqv? id b)))) (list b)))
  (list (area-of (append (stretch from to) (reverse inside))) (area-of (append (stretch to from) inside))))
