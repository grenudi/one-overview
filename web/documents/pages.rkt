#lang at-exp racket/base
;; Every page there is, as the files it is written to. It puts pieces and pictures together, and reads and writes nothing.
(require racket/contract/base racket/list racket/path racket/string
         "../model/web.rkt" "../renders/markdown.rkt" "../renders/interactive.rkt" "../renders/forward.rkt" "pieces.rkt" "pictures.rkt")
(provide (contract-out
          [pages (-> web? #:of string? #:way-home string? (hash/c string? string?))]
          [broken-links (-> (hash/c string? string?) #:way-home string? (listof (cons/c string? string?)))]))

(define title "The web of everything we make")
(define meanings "README.md#what-the-links-mean")
(define (picture-file name) (string-append "pictures/" name ".svg"))

;; of: the thing among them that is this map; its site is where the page to click is served, from the folder above these
;; pages. way-home: the way from these pages to the repository's root.
(define (pages w #:of us #:way-home way-home)
  (define groups (web-clusters w))
  (define of-groups (picture-of-groups w))
  (define of-everything (picture-of-everything w))
  (define around-groups (for/list ([g (in-list groups)]) (picture-around-group w (cluster-id g))))
  (define levels
    (list* (level "groups" "the groups" (picture-of-groups-wide w) of-groups)
           (level "everything" "everything" of-everything #f)
           (for/list ([g (in-list groups)] [picture (in-list around-groups)])
             (level (string-append "group-" (cluster-id g)) (cluster-title g) picture #f))))
  (make-immutable-hash
   (append
    (list (cons "README.md" (front-page w (site-of w us) way-home))
          (cons (string-append served-from "index.html") (interactive-page title w levels))
          (cons "web.html" (forward-page served-from)))
    (for/list ([l (in-list levels)]) (cons (picture-file (level-id l)) (or (level-tall l) (level-picture l))))
    (for/list ([g (in-list groups)]) (cons (group-page (cluster-id g)) (page-of-group w g way-home)))
    (for*/list ([t (in-list (web-things w))] [file (in-list (files-of-thing w t way-home))]) file))))

(define (files-of-thing w t way-home)
  (define id (thing-id t))
  (list (cons (thing-page id) (page-of-thing w t way-home))
        (cons (picture-file (string-append "thing-" id)) (picture-around-thing w id))))

(define served-from "../")
(define (site-of w id)
  (define site (thing-site (web-thing w id)))
  (when (string=? site "") (raise-arguments-error 'pages "this map does not say where it is served" "name" id))
  site)

(define (front-page w site way-home)
  @string-append{# @title

**@md-link["Open it to zoom and click" site]**

@md-image["Our groups, and how the things in them are tied" (picture-file "groups")]

Each arrow says how things in one group use things in the other, and how many times. Closer: a page for each group below, and @md-link["everything in one picture" (picture-file "everything")].

@(string-join (map (lambda (g) (group-in-a-line w g)) (web-clusters w)) "\n\n")

## What the links mean

@kinds-table[w]

@foot[way-home]
})

(define (group-in-a-line w g)
  (define things (map (lambda (id) (md-link (thing-name (web-thing w id)) (thing-page id))) (cluster-own g)))
  @string-append{**@md-link[(cluster-title g) (group-page (cluster-id g))]**. @md-text[(cluster-line g)] @(string-join things ", ").})

(define (page-of-group w g way-home)
  (define guests (remove* (cluster-own g) (cluster-members g)))
  @string-append{# @md-text[(cluster-title g)]

@md-text[(cluster-line g)] @md-link["The whole web" "README.md"]. @md-link["What the links mean" meanings].

@md-image[(string-append (cluster-title g) " and what it is tied to") (picture-file (string-append "group-" (cluster-id g)))]

@things-table[w (cluster-own g)]
@(if (null? guests) "" (string-append "\nThese lie here too:\n\n" (things-table w guests) "\n"))
@foot[way-home]
})

(define (page-of-thing w t way-home)
  (define id (thing-id t))
  (define ties (ties-in-words w id))
  (define groups (filter (lambda (g) (member id (cluster-members g))) (web-clusters w)))
  @string-append{# @md-text[(thing-name t)]

@md-text[(thing-line t)]

Home: @home-link[w id]. In: @(string-join (map (lambda (g) (md-link (cluster-title g) (group-page (cluster-id g)))) groups) ", ").

@md-image[(string-append (thing-name t) " with all its ties") (picture-file (string-append "thing-" id))]

@(if (string=? ties "") "It has no ties to our other things." (string-append ties "\n\n" (md-link "What the links mean" meanings) "."))

@foot[way-home]
})

;; Each link of a page to a file of ours that is not among the pages: the page, and where it points.
(define (broken-links files #:way-home way-home)
  (for*/list ([(file page) (in-hash files)]
              #:when (path-has-extension? file #".md")
              [target (in-list (md-links page))]
              #:unless (or (string-prefix? target "https://") (string-prefix? target way-home) (hash-has-key? files (car (string-split target "#")))))
    (cons file target)))
