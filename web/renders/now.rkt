#lang racket/base
;; Where each place stands, as words and marks: the sentences of a place, how it moves and what it waits for, and the data
;; the page to click colours its picture by. Every sentence is written here, once, for every page.
(require json racket/contract/base racket/list racket/string "../model/web.rkt" "../model/now.rkt")
(provide (contract-out
          [now-says (-> place? (listof string?))]
          [now-on-the-author (-> place? (or/c string? #f))]
          [now-move (-> place? (or/c "today" "week" "quiet" "unknown"))]
          [now-waits (-> place? (listof (cons/c string? exact-positive-integer?)))]
          [now->jsexpr (-> web? (listof place?) jsexpr?)]))

;; The kinds of wait on the author, in the order they are said.
(define kinds '(("hands" . "his hands") ("money" . "his money") ("post" . "a post in his name") ("direction" . "his word on direction")))

(define (of p what) (hash-ref (place-facts p) what #f))

(define (now-waits p)
  (for*/list ([kind (in-list (map car kinds))] [f (in-value (of p kind))] #:when (and f (positive? (fact-count f))))
    (cons kind (fact-count f))))

(define (now-move p)
  (cond [(not (place-landed-week p)) "unknown"]
        [(positive? (place-landed-day p)) "today"]
        [(positive? (place-landed-week p)) "week"]
        [else "quiet"]))

(define (now-says p)
  (append (if (place-unknown p) (list (format "What it is doing is not known: ~a." (place-unknown p))) (work p))
          (landed p)
          '("How close it is to its purpose is not known.")))

(define (work p)
  (define waits (of p "waits"))
  (append (list (doing p))
          (cond [(now-on-the-author p waits) => list]
                [(not waits) (if (of p "unnamed") '() '("Whether it waits on the author is not known: not every base that speaks of it says."))]
                [else (list (nothing p "Waits on nothing from the author." "Nothing that names it waits on the author."))])
          (unnamed p waits)
          (elsewhere p waits)
          (list (next p))))

;; "None" is said of a whole place; of a part of one, only that nothing names it.
(define (nothing p of-all of-what-names-it)
  (if (place-whole-home? p) of-all of-what-names-it))

(define (doing p)
  (define f (of p "doing"))
  (cond [(not f) "What is in progress is not known."]
        [(zero? (fact-count f)) (nothing p "Nothing is in progress." "Nothing that names it is in progress.")]
        [(not (fact-says f)) (format "In progress: ~a, not put in words here." (fact-count f))]
        [else (sentence "In progress: " (fact-says f) (if (> (fact-count f) 1) (format " (and ~a more)" (sub1 (fact-count f))) ""))]))

(define (now-on-the-author p [waits (of p "waits")])
  (define by-kind (for/list ([w (in-list (now-waits p))]) (format "~a for ~a" (cdr (assoc (car w) kinds)) (cdr w))))
  (and waits (positive? (fact-count waits))
       (sentence (string-append "Waits on the author: " (string-join by-kind ", ")
                                (if (fact-day waits) (string-append "; the longest since " (fact-day waits)) ""))
                 (if (fact-says waits) (string-append ": " (fact-says waits)) "")
                 "")))

;; "N wait" or "N more waits", where some were said to wait before.
(define (some-wait f waits)
  (format "~a~a ~a" (fact-count f) (if (and waits (positive? (fact-count waits))) " more" "") (if (= (fact-count f) 1) "waits" "wait")))

(define (unnamed p waits)
  (define f (of p "unnamed"))
  (cond [(not f) '()]
        [(not waits) (list (format "~a on something, and whether on the author is not known." (some-wait f waits)))]
        [else (list (format "~a on something whose kind is not named: perhaps on the author." (some-wait f waits)))]))

(define (elsewhere p waits)
  (define f (of p "elsewhere"))
  (if f
      (list (sentence (string-append (some-wait f waits) " on something else") (if (fact-says f) (string-append ": " (fact-says f)) "") ""))
      '()))

(define (next p)
  (define f (of p "next"))
  (cond [(not f) "What comes next is not known."]
        [(zero? (fact-count f)) (nothing p "Nothing is ready to be taken." "Nothing that names it is ready to be taken.")]
        [(not (fact-says f)) (format "Next: ~a ready, not put in words here." (fact-count f))]
        [else (sentence "Next: " (fact-says f) (format " (~a ready)" (fact-count f)))]))

(define (landed p)
  (define latest (of p "landed"))
  (cond [(not (place-landed-week p)) '()]
        [(zero? (place-landed-week p)) '("Nothing landed in the last week.")]
        [else (define counted (format "Landed: ~a in the last day, ~a in the last week." (place-landed-day p) (place-landed-week p)))
              (list (if (and latest (fact-says latest))
                        (sentence (format "~a The latest, on ~a: " counted (fact-day latest)) (fact-says latest) "")
                        counted))]))

;; Words from a base made a sentence: what is said after them goes before their full stop, and one stop ends it.
(define (sentence head words tail)
  (define bare (string-append head (string-trim words #rx"[ .;:,]+" #:left? #f) tail))
  (if (regexp-match? #rx"[.?!]$" bare) bare (string-append bare ".")))

;; --- the data of the page to click, `now.json` ---
;; readAt: the moment read, ISO 8601. places: by a thing's name: name, move, waits (kind and count), says (the sentences),
;; from, day (commits of the last day, or null), unnamed (waits there with no kind named). groups: by a cluster's name:
;; move, waits. waiting: the places that wait on
;; the author, the longest first. unnamed: those where something waits with no kind named, most first. unasked: all those of
;; which it is not known whether they wait on the author. moving: those moved in the last day, most first.
(define (now->jsexpr w places)
  (define by-id (for/hash ([p (in-list places)]) (values (place-thing p) p)))
  (define named (for/list ([t (in-list (web-things w))] #:when (hash-ref by-id (thing-id t) #f)) (hash-ref by-id (thing-id t))))
  (define waiting (filter (lambda (p) (pair? (now-waits p))) named))
  (define unasked (filter (lambda (p) (not (of p "waits"))) named))
  (define (unnamed-there p) (let ([f (of p "unnamed")]) (if f (fact-count f) 0)))
  (define unnamed (filter (lambda (p) (positive? (unnamed-there p))) named))
  (define moving (filter (lambda (p) (equal? (now-move p) "today")) named))
  (define (since p) (let ([f (of p "waits")]) (or (and f (fact-day f)) "9999")))
  (define (marks move waits)
    (hasheq 'move move 'waits (for/list ([w (in-list waits)]) (hasheq 'kind (car w) 'count (cdr w)))))
  (define (of-group c)
    (define members (filter-map (lambda (id) (hash-ref by-id id #f)) (cluster-own c)))
    (define summed
      (for*/list ([kind (in-list (map car kinds))]
                  [count (in-value (for*/sum ([p (in-list members)] [w (in-list (now-waits p))] #:when (equal? (car w) kind)) (cdr w)))]
                  #:when (positive? count))
        (cons kind count)))
    (marks (of-members (map now-move members)) summed))
  (hasheq 'readAt (if (null? places) (json-null) (first (sort (map place-read-at places) string<?)))
          'places (for/hasheq ([p (in-list named)])
                    (define t (web-thing w (place-thing p)))
                    (values (string->symbol (place-thing p))
                            (hash-set* (marks (now-move p) (now-waits p))
                                       'name (thing-name t) 'says (now-says p) 'from (place-read-from p)
                                       'day (or (place-landed-day p) (json-null)) 'unnamed (unnamed-there p))))
          'groups (for/hasheq ([c (in-list (web-clusters w))]) (values (string->symbol (cluster-id c)) (of-group c)))
          'waiting (map place-thing (sort waiting string<? #:key since))
          'unnamed (map place-thing (sort unnamed > #:key unnamed-there))
          'unasked (map place-thing unasked)
          'moving (map place-thing (sort moving > #:key place-landed-day))))

;; How a group moves: as its liveliest member; quiet only when each is known to be.
(define (of-members moves)
  (cond [(member "today" moves) "today"]
        [(member "week" moves) "week"]
        [(and (pair? moves) (andmap (lambda (move) (equal? move "quiet")) moves)) "quiet"]
        [else "unknown"]))
