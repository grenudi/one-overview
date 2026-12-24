#lang racket/base
;; One web page that holds everything it needs: a picture of each level, to zoom and drag; how it is laid out, how its
;; arrows run and when its links speak, to choose; the kinds of link, to switch off and on; and what a thing is, with its
;; links and the way to its home, when it is clicked. Every place in it is worked out before: its script only moves parts
;; to them. One thing it asks of the network: where each place stands now, which changes too often to be written into it.
;; Without an answer the page works all the same and says that now is not known.
(require json racket/contract/base racket/runtime-path racket/file racket/list racket/string xml
         "../model/web.rkt" "../layout/choices.rkt")
(provide (contract-out
          [struct level ([id string?] [title string?] [group string?] [note string?] [labelled? boolean?]
                         [web web?] [picture string?] [views (non-empty-listof hash?)])]
          [interactive-page (-> string? (non-empty-listof level?) #:findings (listof hash?) #:now string? string?)]))

;; group: the heading it stands under among the levels. note: what is said above its picture, or nothing.
;; labelled?: whether its links speak before anything is chosen. web: what a click on its picture tells of.
;; picture: an SVG whose parts carry data-thing, data-cluster, data-name and data-link. views: for each pair of layout and
;; arrows that may be shown, where those parts stand.
(struct level (id title group note labelled? web picture views))
(define-runtime-path script-file "interactive.js")
(define-runtime-path style-file "interactive.css")

;; findings: what the page tells of a link between two things besides what it is: from, to, principle, says, settles, stands.
;; now: the address of the data of where each place stands (renders/now.rkt), read by the page when it opens.
(define (interactive-page title levels #:findings findings #:now now)
  (define webs (remove-duplicates (map level-web levels)))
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
                         (div ((id "choices"))
                              ,(choosing "level" "Show" (level-options levels))
                              ,(choosing "layout" "Layout" (layout-options))
                              ,(choosing "router" "Arrows" (map (lambda (r) (option (choice-id r) (choice-title r) (choice-means r))) routers))
                              ,(choosing "labels" "Labels" (list (option "always" "always" "Every link says what it means.")
                                                                 (option "pointed" "of what you point at" "A link speaks when its thing is pointed at."))))
                         (div ((id "kinds")))
                         (button ((id "now") (aria-pressed "false") (title "Where each place stands: what moves, and what waits and on whom.")) "Now")
                         (button ((id "whole")) "Fit")
                         (span ((class "hint")) "Drag, zoom, or click a thing. A greyed choice would mislead here, or has nothing to show."))
                 (p ((id "note")))
                 (main ()
                       (div ((id "stage"))
                            ,@(map level-shown levels))
                       (aside ((id "about") (hidden "hidden"))))
                 (script ((id "data") (type "application/json")) ,(raw (data->json levels webs findings now)))
                 (script () ,(raw (file->string script-file))))))))

(define (option value text means) `(option ((value ,value) (title ,means)) ,text))
(define (choosing id says options) `(label () ,says " " (select ((id ,id)) ,@options)))

(define (level-options levels)
  (define (one l) `(option ((value ,(level-id l))) ,(level-title l)))
  (for/list ([same (in-list (group-by level-group levels))])
    `(optgroup ((label ,(level-group (first same)))) ,@(map one same))))

;; Two layouts of one title are one choice: the reader's window decides between them.
(define (layout-options)
  (for/list ([l (in-list (remove-duplicates layouts #:key choice-title))])
    (option (choice-title l) (choice-title l) (choice-means l))))

;; Text that is markup or code already, to be written as it is.
(define (raw text) (cdata #f #f text))

;; No "<" stands in the data, so that nothing in it can begin or end a script or a comment.
(define (data->json levels webs findings now)
  (define title-of (for/hash ([l (in-list layouts)]) (values (choice-id l) (choice-title l))))
  (define text
    (jsexpr->string
     (hasheq 'webs (map web->jsexpr webs) 'findings findings 'now now
             'levels (for/list ([l (in-list levels)])
                       (hasheq 'id (level-id l) 'web (index-of webs (level-web l)) 'note (level-note l) 'labelled (level-labelled? l)
                               'views (for/list ([v (in-list (level-views l))])
                                        (hash-set v 'title (hash-ref title-of (hash-ref v 'layout)))))))))
  (string-replace text "<" "\\u003c"))

(define (web->jsexpr w)
  (hasheq 'kinds (for/list ([k (in-list (web-kinds w))]) (hasheq 'id (kind-id k) 'says (kind-says k) 'means (kind-means k)))
          'things (for/list ([t (in-list (web-things w))])
                    (hasheq 'id (thing-id t) 'name (thing-name t) 'line (thing-line t) 'sort (thing-sort t) 'note (thing-note t)
                            'home (or (thing-home t) (json-null)) 'site (thing-site t)))
          'relations (for/list ([r (in-list (web-relations w))])
                       (hasheq 'from (relation-from r) 'to (relation-to r) 'kinds (map tie-kind (relation-ties r))))
          'clusters (for/list ([c (in-list (web-clusters w))])
                      (hasheq 'id (cluster-id c) 'title (cluster-title c) 'line (cluster-line c) 'members (cluster-members c)))))

(define (level-shown l)
  `(div ((class "level") (id ,(string-append "level-" (level-id l)))) ,(raw (level-picture l))))
