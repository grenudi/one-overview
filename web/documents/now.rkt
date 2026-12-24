#lang at-exp racket/base
;; The files of the branch `now`: the data the page to click reads, a page for each place with its few sentences, and one
;; that says first who waits on the author and what moves. It reads and writes nothing.
(require json racket/contract/base racket/list racket/string
         "../model/web.rkt" "../model/now.rkt" "../renders/now.rkt" "../renders/markdown.rkt")
(provide (contract-out [now-pages (-> web? (listof place?) #:home string? #:site string? (hash/c string? string?))]
                       [now-data (-> string? string?)]
                       [now-page (-> string? string? string?)]))

;; Where the files stand once the scheduled job wrote them to the branch `now` of the map's repository on GitHub.
(define branch "now")
(define (now-data home)
  (string-append (regexp-replace #rx"^https://github\\.com/" home "https://raw.githubusercontent.com/") "/" branch "/now.json"))
(define (now-page home file) (string-append home "/blob/" branch "/now/" file))

;; home: the repository of the map, on GitHub. site: where the page to click is served.
(define (now-pages w places #:home home #:site site)
  (define data (now->jsexpr w places))
  (define by-id (for/hash ([p (in-list places)]) (values (place-thing p) p)))
  (define named (for/list ([t (in-list (web-things w))] #:when (hash-ref by-id (thing-id t) #f)) t))
  (make-immutable-hash
   (list* (cons "now.json" (string-append (jsexpr->string data) "\n"))
          (cons "now/README.md" (front w by-id data named home site))
          (for/list ([t (in-list named)])
            (cons (string-append "now/" (page-name (thing-id t))) (of-place t (hash-ref by-id (thing-id t)) home))))))

(define (page-name id) (string-append "thing-" id ".md"))

(define (moment iso)
  (define parts (regexp-match #px"^(\\d{4}-\\d{2}-\\d{2})T(\\d{2}:\\d{2})" iso))
  (format "~a at ~a UTC" (second parts) (third parts)))

(define (of-place t p home)
  @string-append{# @md-text[(thing-name t)] now

@(string-join (map md-text (now-says p)) "\n\n")

Read on @(moment (place-read-at p)) from @md-text[(place-read-from p)]. Older than a day, it is old.

@md-link["Every place" "README.md"]. @md-link["What this is" (string-append home "/blob/HEAD/docs/web/" (page-name (thing-id t)))].
})

(define (front w by-id data named home site)
  (define (link id) (md-link (thing-name (web-thing w id)) (page-name id)))
  (define (names ids) (if (null? ids) "None." (string-append (string-join (map link ids) ", ") ".")))
  (define (those move) (for/list ([t (in-list named)] #:when (equal? (now-move (hash-ref by-id (thing-id t))) move)) (thing-id t)))
  (define (unnamed-there id) (hash-ref (hash-ref (hash-ref data 'places) (string->symbol id)) 'unnamed))
  (define (on-what id)
    (md-text (substring (now-on-the-author (hash-ref by-id id)) (string-length "Waits on the author: "))))
  @string-append{# What each place is doing now

Read on @(if (null? named) "no day: nothing was read" (moment (hash-ref data 'readAt))) from what each base answers and from the commits. Older than a day, it is old.
@md-link["See it in the picture" (string-append site "#now=1")]. @md-link["The map" (string-append home "#readme")].

## Waits on the author

@(if (null? (hash-ref data 'waiting)) "No place is known to." (md-table '("Place" "On what") (for/list ([id (in-list (hash-ref data 'waiting))]) (list (link id) (on-what id)))))

@(if (null? (hash-ref data 'unnamed)) "" (string-append "Something waits there and its base does not say on whom: " (string-join (for/list ([id (in-list (hash-ref data 'unnamed))]) (format "~a (~a)" (link id) (unnamed-there id))) ", ") ".\n\n"))Of @(number->string (length (hash-ref data 'unasked))) places it is not known whether they wait on the author.

## Moved in the last day

@names[(hash-ref data 'moving)]

## Moved in the last week, not in the last day

@names[(those "week")]

## Quiet for a week

@names[(those "quiet")]

## Not known

@names[(those "unknown")]

How close each place is to its purpose is not known: no base says it yet.
})
