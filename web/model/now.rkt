#lang racket/base
;; Where each place stood when it was read: what is in progress there, what waits and on whom, what comes next and what
;; landed. What is not known is #f or has no fact. It knows no file, no database and no page.
(require racket/contract/base)

;; One thing said of a place: how many, the words of one of them when they may be shown, and a day.
(struct fact (count says day) #:transparent)
;; read-at: the moment, as ISO 8601. whole-home?: whether what is said is all there is (a whole repository whose base answered). unknown: why nothing is known of its
;; work, or #f. landed-day, landed-week: commits of the last day and week, #f where they say nothing of it. facts: by what.
(struct place (thing read-at read-from whole-home? unknown landed-day landed-week facts) #:transparent)

(define count/c (or/c exact-nonnegative-integer? #f))
(provide
 (contract-out
  [struct fact ([count exact-nonnegative-integer?] [says (or/c string? #f)] [day (or/c string? #f)])]
  [struct place ([thing string?] [read-at string?] [read-from string?] [whole-home? boolean?] [unknown (or/c string? #f)]
                                 [landed-day count/c] [landed-week count/c] [facts (hash/c string? fact?)])]))
