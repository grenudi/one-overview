#lang racket/base
;; Reads the web from a tad base, by its named queries. The only module that knows there is a database.
(require json racket/contract/base racket/list racket/port racket/system "../model/web.rkt")
(provide (contract-out [read-web (-> path-string? web?)]
                       [rows->web (-> (listof hash?) (listof hash?) (listof hash?) (listof hash?) web?)]))

(define (read-web base)
  (rows->web (ask base "web-kinds") (ask base "web-things") (ask base "web-relations") (ask base "web-clusters")))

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

(define (field row name)
  (hash-ref row name (lambda () (raise-arguments-error 'read-web "a row lacks a field" "field" name "row" row))))

(define (ask base query)
  (define tad (or (find-executable-path "tad") (error 'read-web "tad is needed on PATH")))
  (define said (open-output-string))
  (define answer
    (parameterize ([current-directory base] [current-error-port said])
      (with-output-to-string
        (lambda ()
          (unless (system* tad "q" query "--format" "json")
            (error 'read-web "tad q ~a: ~a" query (get-output-string said)))))))
  (string->jsexpr answer))
