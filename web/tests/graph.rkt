#lang racket/base
;; Links as a graph: what can be drawn flat, the fewest that stand in the way, circles, and a flat drawing as bars. Each is
;; checked against graphs whose answer is known, and against a slow way that cannot be wrong.
(require rackunit racket/list
         "../graph/links.rkt" "../graph/numbered.rkt" "../graph/blocks.rkt" "../graph/faces.rkt" "../graph/hit.rkt" "../graph/unfit.rkt"
         "../graph/circles.rkt" "../graph/joined.rkt" "../graph/bars.rkt")

(define (all-tied ids) (for*/list ([pair (in-combinations ids 2)]) (link (first pair) (second pair))))
(define (each-to-each these those) (for*/list ([a (in-list these)] [b (in-list those)]) (link a b)))
(define five (all-tied '("a" "b" "c" "d" "e")))
(define three-and-three (each-to-each '("lab" "layer" "bringup") '("args" "manifest" "maker")))
;; Petersen's graph: two links have to go, and no more (its skewness is 2)
(define petersen
  (for*/list ([i (in-range 5)] [l (in-list (list (list "o" i "o" (modulo (+ i 1) 5)) (list "o" i "i" i) (list "i" i "i" (modulo (+ i 2) 5))))])
    (link (format "~a~a" (first l) (second l)) (format "~a~a" (third l) (fourth l)))))

(test-case "a link is written one way only, and numbers give the links back"
  (check-equal? (link "b" "a") (link "a" "b"))
  (define-values (names near) (numbered five))
  (check-equal? (near->links names near) five)
  (check-equal? (set->list (vector-ref near 0)) '(1 2 3 4)))

(test-case "blocks are what no single node holds together"
  (define two-rounds (append (all-tied '("a" "b" "c")) (all-tied '("c" "d" "e")) (list (link "e" "f"))))
  (check-equal? (sort (map length (blocks two-rounds)) <) '(1 3 3)))

(test-case "Kuratowski's two are not flat; without any one link they are"
  (for ([tangle (list five three-and-three)])
    (check-false (flat? tangle))
    (check-equal? (length (unfit tangle)) 1)
    (for ([l (in-list tangle)]) (check-true (flat? (remove l tangle))))))

(test-case "known answers: six all tied need three links out, Petersen's graph two, a node tied to many none"
  (check-equal? (length (unfit (all-tied '("a" "b" "c" "d" "e" "f")))) 3)
  (check-equal? (length (unfit petersen)) 2)
  (check-equal? (unfit (each-to-each '("library") (for/list ([i (in-range 30)]) (format "p~a" i)))) '()))

(test-case "a web too thick for the fewest: what is left is flat, and the fewest lies between the two numbers"
  (define-values (few sure) (nearly-unfit petersen))
  (check-equal? (list (length few) sure) (list 2 2))
  ; ten all tied: a flat drawing of ten nodes has at most 3 * 10 - 6 links, so 45 - 24 have to go
  (define ten (all-tied (for/list ([i (in-range 10)]) (format "n~a" i))))
  (define-values (out at-least) (nearly-unfit ten))
  (check-true (flat? (remove* out ten)))
  (check-true (<= 1 at-least 21 (length out)) (format "~a ~a" at-least (length out))))

(test-case "a knot is not flat, and is without any one of its links"
  (define k (knot (append petersen (all-tied '("o0" "x" "y")))))
  (check-false (flat? k))
  (for ([l (in-list k)]) (check-true (flat? (remove l k))))
  (check-false (knot (all-tied '("a" "b" "c")))))

;; Some graphs drawn by lot, always the same ones.
(define lot (vector->pseudo-random-generator (vector 6 5 4 3 2 1)))
(define (some-links n share)
  (filter (lambda (_) (< (random lot) share)) (all-tied (for/list ([i (in-range n)]) (format "n~a" i)))))

(test-case "the fewest is what trying every choice finds"
  (for ([_ (in-range 25)])
    (define links (some-links 7 0.75))
    (define out (unfit links))
    (check-true (flat? (remove* out links)))
    (when (pair? out)
      (check-false (for/or ([fewer (in-combinations links (sub1 (length out)))]) (flat? (remove* fewer links)))))))

(test-case "the faces of a flat drawing: Euler's count, and each link once each way"
  (for ([_ (in-range 60)])
    (define links (argmax length (cons '() (blocks (let ([l (some-links 9 0.4)]) (remove* (unfit l) l))))))
    (when (> (length links) 2)
      (define rounds (faces links))
      (check-equal? (+ (- (length (nodes links)) (length links)) (length rounds)) 2)
      (define steps (append-map (lambda (r) (map cons r (append (cdr r) (list (car r))))) rounds))
      (check-false (check-duplicates steps))
      (check-equal? (length steps) (* 2 (length links))))))

(test-case "the fewest things that hit every set, and a quick way that hits them too"
  (check-equal? (hit-all '(#b011 #b110 #b1010) 0) #b010)
  (check-equal? (how-many (hit-all '(#b001 #b010 #b100) 0)) 3)
  (define sets '(#b0011 #b0110 #b1100 #b1001))
  (check-equal? (how-many (hit-all sets 0)) 2)
  (check-true (andmap (lambda (s) (positive? (bitwise-and s (hit-soon sets)))) sets)))

(test-case "circles: those who lead to each other, and nobody else"
  (check-equal? (circles '(("a" . "b") ("b" . "c") ("c" . "a") ("c" . "d") ("e" . "e"))) '(("a" "b" "c") ("e")))
  (check-equal? (circles '(("a" . "b") ("a" . "c") ("b" . "c"))) '()))

(test-case "joined: one block, still flat, with every link there was"
  (define loose (append (each-to-each '("hub") '("a" "b" "c")) (all-tied '("x" "y" "z")) (list (link "p" "q"))))
  (for ([links (list loose (list (link "a" "b")))])
    (define whole (joined links))
    (check-equal? (length (blocks whole)) 1)
    (check-true (flat? whole))
    (check-equal? (remove* whole links) '()))
  (check-true (ormap helper? (nodes (joined loose))))
  (check-false (helper? "hub")))

(test-case "an order in which each node but the first and last lies between two neighbours"
  (define links (joined petersen))
  (define near (neighbours links))
  (define order (between-order links "o0" "o1"))
  (check-equal? (sort order string<?) (nodes links))
  (for ([id (in-list (drop-right (cdr order) 1))])
    (define-values (before after) (splitf-at order (lambda (other) (not (equal? other id)))))
    (check-true (ormap (lambda (n) (and (member n before) #t)) (hash-ref near id)))
    (check-true (ormap (lambda (n) (and (member n (cdr after)) #t)) (hash-ref near id)))))

(test-case "bars: no link stands in the bar of a node it does not concern, and each bar is as wide as asked"
  (define links (joined (remove* (unfit petersen) petersen)))
  (define-values (bar-of x-of) (bars links "o0" #:width (lambda (_) 50) #:room (lambda (_) 10)))
  (for ([(id b) (in-hash bar-of)])
    (check-true (>= (- (bar-to b) (bar-from b)) 50))
    (for ([(l x) (in-hash x-of)])
      (define-values (one other) (values (bar-level (hash-ref bar-of (car l))) (bar-level (hash-ref bar-of (cdr l)))))
      (cond
        [(member id (list (car l) (cdr l))) (check-true (<= (bar-from b) x (- (bar-to b) 10)))]
        [(< (min one other) (bar-level b) (max one other)) (check-false (< (bar-from b) (+ x 5) (bar-to b)))])))
  (check-exn #rx"cannot be drawn flat" (lambda () (bars five "a" #:width (lambda (_) 1) #:room (lambda (_) 1)))))
