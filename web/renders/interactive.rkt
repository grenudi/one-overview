#lang racket/base
;; One web page that holds everything it needs: the pictures at each level, to zoom and drag; the kinds of link, to switch
;; off and on; and what a thing is, with its links and the way to its home, when it is clicked. No other file, no network.
(require json racket/contract/base racket/runtime-path racket/file racket/string xml "../model/web.rkt")
(provide (contract-out
          [struct level ([id string?] [title string?] [picture string?])]
          [interactive-page (-> string? web? (listof level?) string?)]))

;; picture: an SVG whose parts carry data-thing, data-kind, data-from and data-to.
(struct level (id title picture))
(define-runtime-path script-file "interactive.js")
(define-runtime-path style-file "interactive.css")

(define (interactive-page title w levels)
  (string-append
   "<!DOCTYPE html>\n"
   (xexpr->string
    `(html ((lang "en"))
           (head ()
                 (meta ((charset "utf-8")))
                 (meta ((name "viewport") (content "width=device-width,initial-scale=1")))
                 (title () ,title)
                 (style () ,(raw (file->string style-file))))
           (body ()
                 (header ()
                         (h1 () ,title)
                         (label ((for "level")) "Show ")
                         (select ((id "level")) ,@(map (lambda (l) `(option ((value ,(level-id l))) ,(level-title l))) levels))
                         (span ((id "kinds")))
                         (button ((id "whole")) "Fit"))
                 (main ()
                       (div ((id "stage"))
                            ,@(map (lambda (l) `(div ((class "level") (id ,(string-append "level-" (level-id l)))) ,(raw (level-picture l)))) levels))
                       (aside ((id "about")) (p () "Click a thing to see what it is and what it is tied to.")))
                 (script ((id "web") (type "application/json")) ,(raw (web->json w)))
                 (script () ,(raw (file->string script-file))))))))

;; Text that is markup or code already, to be written as it is.
(define (raw text) (cdata #f #f text))

;; No "<" stands in the data, so that nothing in it can begin or end a script or a comment.
(define (web->json w)
  (define text
    (jsexpr->string
     (hasheq 'kinds (for/list ([k (in-list (web-kinds w))]) (hasheq 'id (kind-id k) 'says (kind-says k) 'means (kind-means k)))
             'things (for/list ([t (in-list (web-things w))])
                       (hasheq 'id (thing-id t) 'name (thing-name t) 'line (thing-line t) 'sort (thing-sort t) 'note (thing-note t) 'home (or (thing-home t) (json-null))))
             'relations (for/list ([r (in-list (web-relations w))])
                          (hasheq 'from (relation-from r) 'to (relation-to r) 'kinds (map tie-kind (relation-ties r))))
             'clusters (for/list ([c (in-list (web-clusters w))])
                         (hasheq 'id (cluster-id c) 'title (cluster-title c) 'line (cluster-line c) 'members (cluster-members c))))))
  (string-replace text "<" "\\u003c"))
