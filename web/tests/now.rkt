#lang racket/base
;; Where each place stands, in words and marks: what is known is said plainly, what is not is said to be not known.
(require rackunit json racket/list racket/string "../model/web.rkt" "../model/now.rkt" "../renders/now.rkt"
         "../documents/now.rkt" "../sources/tad.rkt" "samples.rkt")

(define (of thing #:day [day 0] #:week [week 0] #:whole? [whole? #t] #:unknown [unknown #f] . facts)
  (place thing "2026-12-24T03:00:00Z" "us/saw at 7f7ee39; its commits" whole? unknown day week (apply hash facts)))

(define busy
  (of "saw" #:day 4 #:week 31
      "doing" (fact 2 "The saw cuts faster" #f)
      "waits" (fact 3 "one moment of the author's hands" "2026-11-04")
      "hands" (fact 2 #f #f)
      "direction" (fact 1 #f #f)
      "elsewhere" (fact 1 "a part that is not there yet" #f)
      "next" (fact 7 "A sharper tooth" #f)
      "landed" (fact 1 "the saw starts cold" "2026-12-23")))

(test-case "a busy place says what is in progress, what waits and on whom, what comes next and what landed"
  (check-equal?
   (now-says busy)
   '("In progress: The saw cuts faster (and 1 more)."
     "Waits on the author: his hands for 2, his word on direction for 1; the longest since 2026-11-04: one moment of the author's hands."
     "1 more waits on something else: a part that is not there yet."
     "Next: A sharper tooth (7 ready)."
     "Landed: 4 in the last day, 31 in the last week. The latest, on 2026-12-23: the saw starts cold."
     "How close it is to its purpose is not known."))
  (check-equal? (now-move busy) "today")
  (check-equal? (now-waits busy) '(("hands" . 2) ("direction" . 1))))

(test-case "what is not known is said to be so, and what may not be shown is only counted"
  (define quiet (of "plane" "doing" (fact 1 #f #f) "next" (fact 0 #f #f) "unnamed" (fact 5 #f #f)))
  (check-equal? (now-says quiet)
                '("In progress: 1, not put in words here."
                  "5 wait on something, and whether on the author is not known."
                  "Nothing is ready to be taken."
                  "Nothing landed in the last week."
                  "How close it is to its purpose is not known."))
  (check-equal? (now-move quiet) "quiet")
  (define silent (of "plane" "doing" (fact 0 #f #f)))
  (check-equal? (take (now-says silent) 3)
                '("Nothing is in progress."
                  "Whether it waits on the author is not known: not every base that speaks of it says."
                  "What comes next is not known."))
  (define unread (of "words" #:day #f #:week #f #:whole? #f #:unknown "a fork: its commits are its upstream's"))
  (check-equal? (now-says unread)
                '("What it is doing is not known: a fork: its commits are its upstream's."
                  "How close it is to its purpose is not known."))
  (check-equal? (now-move unread) "unknown"))

(test-case "a wait of no named kind is said beside what is on the author, and after nothing on him"
  (define both (of "saw" "waits" (fact 1 #f #f) "money" (fact 1 #f #f) "unnamed" (fact 1 #f #f) "elsewhere" (fact 2 #f #f)))
  (check-equal? (take (drop (now-says both) 1) 3)
                '("Waits on the author: his money for 1."
                  "1 more waits on something whose kind is not named: perhaps on the author."
                  "2 more wait on something else."))
  (define none (of "saw" "waits" (fact 0 #f #f) "elsewhere" (fact 5 "a part" #f)))
  (check-equal? (take (drop (now-says none) 1) 2)
                '("Waits on nothing from the author." "5 wait on something else: a part.")))

(test-case "a place only others speak of does not claim that nothing is in progress, waits or is ready there"
  (define spoken (of "notes" #:whole? #f "doing" (fact 0 #f #f) "waits" (fact 0 #f #f) "next" (fact 0 #f #f)))
  (check-equal? (take (now-says spoken) 3)
                '("Nothing that names it is in progress."
                  "Nothing that names it waits on the author."
                  "Nothing that names it is ready to be taken.")))

(define places (list busy (of "plane" #:week 2 "doing" (fact 0 #f #f)) (of "words" #:day #f #:week #f #:unknown "no base")))

(test-case "the page gets every place, each group as its best and all it waits for, and who waits, who moves and who may"
  (define data (now->jsexpr small places))
  (check-equal? (hash-ref data 'readAt) "2026-12-24T03:00:00Z")
  (check-equal? (hash-ref data 'waiting) '("saw"))
  (check-equal? (hash-ref data 'unasked) '("plane" "words"))
  (check-equal? (hash-ref data 'unnamed) '())
  (define vague (now->jsexpr small (list (of "saw" "unnamed" (fact 4 #f #f)) (of "plane" "unnamed" (fact 9 #f #f)))))
  (check-equal? (hash-ref vague 'unnamed) '("plane" "saw"))
  (check-equal? (hash-ref (hash-ref (hash-ref vague 'places) 'saw) 'unnamed) 4)
  (check-equal? (hash-ref data 'moving) '("saw"))
  (check-equal? (hash-ref (hash-ref (hash-ref data 'places) 'saw) 'move) "today")
  (check-equal? (hash-ref (hash-ref (hash-ref data 'places) 'saw) 'name) "saw")
  (define groups (hash-ref data 'groups))
  (check-equal? (hash-ref (hash-ref groups 'tools) 'move) "today")
  (check-equal? (hash-ref (hash-ref groups 'tools) 'waits) (list (hasheq 'kind "hands" 'count 2) (hasheq 'kind "direction" 'count 1)))
  (check-equal? (hash-ref (hash-ref groups 'base) 'move) "unknown")
  (check-not-exn (lambda () (jsexpr->string data))))

(test-case "a group is quiet only when all of it is known to be"
  (define (tools . places) (hash-ref (hash-ref (hash-ref (now->jsexpr small places) 'groups) 'tools) 'move))
  (check-equal? (tools (of "saw") (of "plane" #:day #f #:week #f)) "unknown")
  (check-equal? (tools (of "saw" #:week 1) (of "plane" #:day #f #:week #f)) "week"))

(test-case "a page for each place, and one that says first who waits and what moves"
  (define files (now-pages small places #:home "https://github.com/us/notes" #:site "https://us.example/"))
  (check-equal? (sort (hash-keys files) string<?) '("now.json" "now/README.md" "now/thing-plane.md" "now/thing-saw.md" "now/thing-words.md"))
  (check-true (string-contains? (hash-ref files "now/thing-saw.md") "In progress: The saw cuts faster (and 1 more)."))
  (check-true (string-contains? (hash-ref files "now/thing-saw.md") "2026-12-24 at 03:00 UTC"))
  (define front (hash-ref files "now/README.md"))
  (check-true (regexp-match? #rx"(?s:Waits on the author.*\\[saw\\]\\(thing-saw.md\\).*his hands for 2)" front))
  (check-true (regexp-match? #rx"(?s:Of 2 places it is not known whether they wait on the author.*Moved)" front))
  (check-true (regexp-match? #rx"(?s:## Not known.*\\[words\\])" front))
  (check-false (string-contains? front "<")))

(test-case "rows as tad answers them"
  (define read
    (rows->now (list (hasheq 'thing "saw" 'read_at "2026-12-24T03:00:00Z" 'read_from "its commits" 'whole_home #f
                             'unknown (json-null) 'landed_day 1 'landed_week 2))
               (list (hasheq 'thing "saw" 'what "doing" 'count 1 'says (json-null) 'day (json-null)))))
  (check-equal? read (list (place "saw" "2026-12-24T03:00:00Z" "its commits" #f #f 1 2 (hash "doing" (fact 1 #f #f))))))
