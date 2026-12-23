#lang at-exp racket/base
;; Every page there is, as the files it is written to. It puts pieces and pictures together, and reads and writes nothing.
(require racket/contract/base racket/list racket/path racket/string
         "../model/web.rkt" "../model/flow.rkt" "../views/levels.rkt"
         "../renders/markdown.rkt" "../renders/interactive.rkt" "../renders/forward.rkt" "pieces.rkt" "pictures.rkt")
(provide (contract-out
          [pages (-> web? (listof flow?) #:of string? #:way-home string? (hash/c string? string?))]
          [broken-links (-> (hash/c string? string?) #:way-home string? (listof (cons/c string? string?)))]))

(define title "The web of everything we make")
(define meanings "README.md#what-the-links-mean")
(define (picture-file name) (string-append "pictures/" name ".svg"))

;; of: the thing among them that is this map; its site is where the page to click is served, from the folder above these
;; pages. way-home: the way from these pages to the repository's root.
(define (pages w flows #:of us #:way-home way-home)
  (define groups (web-clusters w))
  (make-immutable-hash
   (append
    (list (cons "README.md" (front-page w (site-of w us) way-home))
          (cons (string-append served-from "index.html") (interactive-page title (levels-to-click w flows)))
          (cons "web.html" (forward-page served-from))
          (cons (picture-file "groups") (picture-of-groups w))
          (cons (picture-file "everything") (picture-of-everything w)))
    (for/list ([g (in-list groups)])
      (cons (picture-file (string-append "group-" (cluster-id g))) (picture-around-group w (cluster-id g))))
    (for/list ([g (in-list groups)]) (cons (group-page (cluster-id g)) (page-of-group w g way-home)))
    (for*/list ([t (in-list (web-things w))] [file (in-list (files-of-thing w t way-home))]) file))))

;; The pictures of the page to click: the groups, everything, each group with what it is tied to, and the flows.
(define (levels-to-click w flows)
  (define (of-the-web id title shown #:labelled? [labelled? #t])
    (define-values (picture views) (to-choose id w shown))
    (level id title "The web" "" labelled? w picture views))
  (define (of-a-flow f)
    (define id (string-append "flow-" (flow-id f)))
    (define-values (picture views) (to-choose id (flow-web f) (flow-web f)))
    (level id (string-append "Flow: " (lowered (flow-title f))) "Flows: from a wish to something observed"
           (string-append (flow-line f) " A flow, not a part of the web. Read from " (flow-read-from f) ".")
           #t (flow-web f) picture views))
  (append
   (list (of-the-web "groups" "the groups" (as-clusters w))
         (of-the-web "everything" "everything" w #:labelled? #f))
   (for/list ([g (in-list (web-clusters w))])
     (of-the-web (string-append "group-" (cluster-id g)) (cluster-title g) (around-cluster w (cluster-id g))))
   (map of-a-flow flows)))

(define (lowered words) (string-append (string-downcase (substring words 0 1)) (substring words 1)))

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

**@md-link["Open it to zoom and click, and to choose how it is laid out" site]**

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
