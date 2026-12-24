#lang racket/base
;; Reads the web and the flows from a tad base, by its named queries. The only module that knows there is a database.
(require json racket/contract/base racket/list racket/port racket/system "../model/web.rkt" "../model/flow.rkt" "../model/now.rkt"
         "../judgements/judgement.rkt")
(provide (contract-out [read-web (-> path-string? web?)]
                       [read-now (-> path-string? (listof place?))]
                       [rows->now (-> (listof hash?) (listof hash?) (listof place?))]
                       [read-flows (-> path-string? (listof flow?))]
                       [read-roles (-> path-string? roles?)]
                       [read-known (-> path-string? (listof known?))]
                       [rows->web (-> (listof hash?) (listof hash?) (listof hash?) (listof hash?) web?)]))

(define (read-web base)
  (rows->web (ask base "web-kinds") (ask base "web-things") (ask base "web-relations") (ask base "web-clusters")))

;; Where each place stood when it was last read, as `overview now` wrote it.
(define (read-now base) (rows->now (ask base "now-places") (ask base "now-facts")))

(define (rows->now places facts)
  (define by-thing (group-by (lambda (row) (field row 'thing)) facts))
  (for/list ([row (in-list places)])
    (define mine (or (findf (lambda (rows) (equal? (field (first rows) 'thing) (field row 'thing))) by-thing) '()))
    (apply place
           (append (map (lambda (name) (field row name)) '(thing read_at read_from whole_home unknown landed_day landed_week))
                   (list (for/hash ([f (in-list mine)])
                           (values (field f 'what) (fact (field f 'count) (field f 'says) (field f 'day)))))))))

(define (read-flows base)
  (define kinds (ask base "flow-kinds"))
  (for/list ([row (in-list (ask base "flows"))])
    (define (of-this query) (ask base query "--of" (field row 'id)))
    (flow (field row 'id) (field row 'title) (field row 'line) (field row 'read_from)
          (rows->web kinds (of-this "flow-things") (of-this "flow-relations") (of-this "flow-clusters")))))

;; What the judgements read a web by, and what was said of what they found.
(define (read-roles base)
  (define rows (ask base "web-roles"))
  (define (named role) (for/list ([row (in-list rows)] #:when (equal? (field row 'role) role)) (field row 'name)))
  (roles (named "tool") (named "bundle") (named "need")))

(define (read-known base)
  (for/list ([row (in-list (ask base "web-known"))])
    (apply known (map (lambda (name) (field row name)) '(judgement from to stands why tracked_at said_on)))))

(define (rows->web kinds things relations members)
  (make-web
   (for/list ([row (in-list kinds)]) (kind (field row 'id) (field row 'says) (field row 'means)))
   (for/list ([row (in-list things)])
     (apply thing (map (lambda (name) (field row name)) '(id name line sort nature note home site))))
   (for/list ([row (in-list relations)])
     (relation (field row 'from) (field row 'to) (list (tie (field row 'kind) 1))))
   (for/list ([rows (in-list (group-by (lambda (row) (field row 'id)) members))])
     (define (named rows) (map (lambda (row) (field row 'thing)) rows))
     (define first-row (first rows))
     (cluster (field first-row 'id) (field first-row 'title) (field first-row 'line)
              (named (filter (lambda (row) (field row 'own)) rows))
              (named rows)))))

;; A field that is there but holds nothing is #f.
(define (field row name)
  (define value (hash-ref row name (lambda () (raise-arguments-error 'rows->web "a row lacks a field" "field" name "row" row))))
  (if (eq? value (json-null)) #f value))

(define (ask base query . arguments)
  (define tad (or (find-executable-path "tad") (error 'ask "tad is needed on PATH")))
  (define said (open-output-string))
  (define answer
    (parameterize ([current-directory base] [current-error-port said])
      (with-output-to-string
        (lambda ()
          (unless (apply system* tad "q" query (append arguments '("--format" "json")))
            (error 'ask "tad q ~a: ~a" query (get-output-string said)))))))
  (string->jsexpr answer))
