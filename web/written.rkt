#lang racket/base
;; The pages as files in a folder: writing them, and what of the folder is not as the pages say.
(require racket/contract/base racket/file racket/list racket/path)
(provide (contract-out
          [write-pages (-> (hash/c string? string?) path-string? void?)]
          [not-as-written (-> (hash/c string? string?) path-string? (listof (cons/c string? string?)))]))

(define (write-pages files folder)
  (for ([(file text) (in-hash files)])
    (make-parent-directory* (build-path folder file))
    (display-to-file text (build-path folder file) #:exists 'truncate)))

;; A file that is missing, that says something else, or that is no page any more, each with which of these it is.
(define (not-as-written files folder)
  (define there
    (if (directory-exists? folder)
        (for/list ([file (in-directory folder)] #:when (file-exists? file)) (path->string (find-relative-path (path->complete-path folder) (path->complete-path file))))
        '()))
  (define (state file)
    (cond [(not (file-exists? (build-path folder file))) "is not written"]
          [(equal? (file->string (build-path folder file)) (hash-ref files file)) #f]
          [else "is not what the rows write"]))
  (sort (append (for*/list ([file (in-hash-keys files)] [why (in-value (state file))] #:when why) (cons file why))
                (for/list ([file (in-list there)] #:unless (hash-has-key? files file)) (cons file "is no page any more: remove it")))
        string<? #:key car))
