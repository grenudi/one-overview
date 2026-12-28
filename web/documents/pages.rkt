#lang at-exp racket/base
;; Every page there is, as the files it is written to. It puts pieces and pictures together, and reads and writes nothing.
(require racket/contract/base racket/list racket/path racket/string
         "../model/web.rkt" "../model/flow.rkt" "../views/levels.rkt"
         "../renders/markdown.rkt" "../renders/interactive.rkt" "../renders/forward.rkt" "../renders/continuous.rkt" "pieces.rkt" "pictures.rkt" "judged.rkt"
         "../layout/side-by-side.rkt" "../judgements/judgement.rkt" "../judgements/all.rkt" "now.rkt")
(provide (contract-out
          [pages (-> web? (listof flow?) roles? (listof finding?) #:of string? #:way-home string? (hash/c string? string?))]
          [broken-links (-> (hash/c string? string?) #:way-home string? (listof (cons/c string? string?)))]))

(define title "The web of everything we make")
(define meanings "README.md#what-the-links-mean")
(define (picture-file name) (string-append "pictures/" name ".svg"))

;; of: the thing among them that is this map; its site is where the page to click is served, from the folder above these
;; pages. way-home: the way from these pages to the repository's root.
(define (pages w flows r findings #:of us #:way-home way-home)
  (define groups (web-clusters w))
  (define levels (levels-to-click w flows findings))
  (define found (concerned findings))
  (define findings-picture (and (pair? found) (picture-file "judgements")))
  (make-immutable-hash
   (append
    (list (cons "README.md" (front-page w (site-of w us) (home-of w us) way-home))
          (cons (string-append served-from "index.html") (interactive-page title levels #:findings (append-map finding->jsexpr findings) #:now (now-data (home-of w us))))
          (cons (string-append served-from near "things.json")
                (continuous-rows w #:page-of (lambda (id) (string-append (home-of w us) "/blob/HEAD/docs/web/" (thing-page id))) #:now (now-data (home-of w us))))
          (cons "judgements.md" (page-of-findings w r judgements findings #:picture findings-picture #:flatness (flatness levels) #:way-home way-home))
          (cons "web.html" (forward-page served-from))
          (cons (picture-file "groups") (picture-of-groups w))
          (cons (picture-file "everything") (picture-of-everything w)))
    (if findings-picture (list (cons findings-picture (picture-of-findings w (among w found) (against findings)))) '())
    (for/list ([g (in-list groups)])
      (cons (picture-file (string-append "group-" (cluster-id g))) (picture-around-group w (cluster-id g))))
    (for/list ([g (in-list groups)]) (cons (group-page (cluster-id g)) (page-of-group w g way-home)))
    (append* (side-by-side (lambda (t) (files-of-thing w t (home-of w us) way-home)) (web-things w))))))

;; The pictures of the page to click: the groups, everything, each group with what it is tied to, and the flows.
(define (levels-to-click w flows findings)
  (define marked (against findings))
  (define (of-the-web id title shown #:labelled? [labelled? #t])
    (define-values (picture views) (to-choose id w shown #:against marked))
    (level id title "The web" "" labelled? w picture views))
  (define (of-a-flow f)
    (define id (string-append "flow-" (flow-id f)))
    (define-values (picture views) (to-choose id (flow-web f) (flow-web f) #:against '()))
    (level id (string-append "Flow: " (lowered (flow-title f))) "Flows: from a wish to something observed"
           (string-append (flow-line f) " A flow, not a part of the web. Read from " (flow-read-from f) ".")
           #t (flow-web f) picture views))
  (side-by-side
   (lambda (work) (work))
   (append
    (list (lambda () (of-the-web "groups" "the groups" (as-clusters w)))
          (lambda () (of-the-web "everything" "everything" w #:labelled? #f)))
    (for/list ([g (in-list (web-clusters w))])
      (lambda () (of-the-web (string-append "group-" (cluster-id g)) (cluster-title g) (around-cluster w (cluster-id g)))))
    (for/list ([f (in-list flows)]) (lambda () (of-a-flow f))))))

;; Of each picture of the web that can be drawn flat: how many links it has, how many of them were left out, and how many surely must be.
(define (flatness levels)
  (for*/list ([l (in-list levels)] #:when (equal? (level-group l) "The web")
              [v (in-value (findf (lambda (v) (equal? (hash-ref v 'layout) "flat")) (level-views l)))] #:when v)
    (list (level-title l) (length (hash-ref (hash-ref v 'places) 'links)) (length (hash-ref v 'unfit)) (hash-ref v 'atLeast))))

(define (lowered words) (string-append (string-downcase (substring words 0 1)) (substring words 1)))

(define (files-of-thing w t home way-home)
  (define id (thing-id t))
  (list (cons (thing-page id) (page-of-thing w t home way-home))
        (cons (picture-file (string-append "thing-" id)) (picture-around-thing w id))))

(define served-from "../")
;; Another page of the same things, Continuous UI over our rows: built by web/continuous-ui, it reads the rows written here.
(define near "near/")
;; The repository of the map itself on GitHub: the branch `now` with where each place stands is read from there.
(define (home-of w id)
  (or (thing-home (web-thing w id)) (raise-arguments-error 'pages "this map does not say where it lives" "name" id)))

(define (site-of w id)
  (define site (thing-site (web-thing w id)))
  (when (string=? site "") (raise-arguments-error 'pages "this map does not say where it is served" "name" id))
  site)

(define (front-page w site home way-home)
  @string-append{# @title

**@md-link["Open it to zoom and click, and to choose how it is laid out" site]**

@md-link["What each place is doing now, and what waits and on whom" (now-page home "README.md")], read every few hours; in the page to click it is the button Now.

**@md-link["Come nearer to a thing, and it says more" (string-append site near)]**: the same things and links on Continuous UI, for a finger, a mouse or a hand.

@md-image["Our groups, and how the things in them are tied" (picture-file "groups")]

Each arrow says how things in one group use things in the other, and how many times. Closer: a page for each group below, and @md-link["everything in one picture" (picture-file "everything")].

@(string-join (map (lambda (g) (group-in-a-line w g)) (web-clusters w)) "\n\n")

## What our principles say of it

@md-link["What the principles of our canon find in these ties" "judgements.md"], with the reasons.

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

(define (page-of-thing w t home way-home)
  (define id (thing-id t))
  (define ties (ties-in-words w id))
  (define groups (filter (lambda (g) (member id (cluster-members g))) (web-clusters w)))
  @string-append{# @md-text[(thing-name t)]

@md-text[(thing-line t)]

Home: @home-link[w id]. In: @(string-join (map (lambda (g) (md-link (cluster-title g) (group-page (cluster-id g)))) groups) ", ").

@md-link["How it stands now" (now-page home (thing-page id))]: what it is doing, what it waits on and what comes next.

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
