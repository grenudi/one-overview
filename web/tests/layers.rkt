#lang racket/base
;; Dependencies point inward: each layer may use only the layers named for it here, and only the source may reach out of the
;; program. A renderer that asks a source, another renderer or the machine fails this test.
(require rackunit racket/list racket/path racket/runtime-path racket/set syntax/modcode)
(define-runtime-path here "..")

(define may-use
  (hash "model" '("model")
        "graph" '("graph")
        "judgements" '("model" "graph" "judgements")
        "sources" '("model" "judgements")
        "views" '("model")
        "layout" '("model" "graph" "layout")
        "renders" '("model" "layout")
        "documents" '("model" "judgements" "views" "layout" "renders" "documents")))

;; Libraries that reach files, programs or the network, and who may use them: the page to click reads its own style and
;; script, which lie beside it.
(define reaching '(racket/system racket/file racket/port racket/tcp racket/udp db net/url net/http-client ffi/unsafe))
(define allowed-to-reach (hash "tad.rkt" '(racket/system racket/port) "interactive.rkt" '(racket/file)))

;; What a module needs, as its compiled form says: files of ours, or libraries.
(define (needs file)
  (for*/list ([phase (in-list (module-compiled-imports (get-module-code file)))]
              [index (in-list (cdr phase))]
              [name (in-value (let-values ([(name base) (module-path-index-split index)]) name))])
    (if (string? name) (simple-form-path (build-path (path-only file) name)) name)))
(define (files-needed file) (filter path? (needs file)))

(define (layer-of file) (path->string (first (explode-path (find-relative-path (simple-form-path here) (simple-form-path file))))))
(define (name-of file) (path->string (file-name-from-path file)))
(define (modules folder)
  (for/list ([file (in-directory (build-path here folder))] #:when (path-has-extension? file #".rkt")) file))

(define (wrong-needs layer files)
  (for*/list ([file (in-list files)] [need (in-list (files-needed file))] #:unless (member (layer-of need) (hash-ref may-use layer)))
    (list (name-of file) (name-of need))))
(define (reaches-out files)
  (for*/list ([file (in-list files)] [need (in-list (needs file))]
              #:when (and (memq need reaching) (not (memq need (hash-ref allowed-to-reach (name-of file) '())))))
    (list (name-of file) need)))

(for ([layer (in-hash-keys may-use)])
  (check-not-equal? (modules layer) '() layer)
  (check-equal? (wrong-needs layer (modules layer)) '() layer)
  (check-equal? (reaches-out (modules layer)) '() layer))

(test-case "a renderer that asked the source, as main does, or a file, as written does, would be caught"
  (check-not-false (member '("main.rkt" "tad.rkt") (wrong-needs "renders" (list (build-path here "main.rkt")))))
  (check-not-false (member '("written.rkt" racket/file) (reaches-out (list (build-path here "written.rkt"))))))

(test-case "every module has a test that uses it"
  (define tested (list->set (append-map files-needed (modules "tests"))))
  (for* ([layer (in-hash-keys may-use)] [m (in-list (modules layer))])
    (check-true (set-member? tested (simple-form-path m)) (path->string m))))
