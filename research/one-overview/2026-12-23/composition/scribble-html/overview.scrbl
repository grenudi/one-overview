#lang scribble/manual
@; The trial of stock Scribble on the same facts: HTML, which it does best. Run from the repository's root:
@;   scribble --html --dest OUT research/one-overview/2026-12-23/composition/scribble-html/overview.scrbl
@(require "../../../../../web/sources/tad.rkt" "../../../../../web/model/web.rkt")
@(define w (read-web (current-directory)))
@(define (things ids)
   (tabular #:sep (hspace 2) #:row-properties '(bottom-border ())
     (cons (list (bold "Thing") (bold "What it is for"))
           (for/list ([id ids]) (list (hyperlink (thing-home (web-thing w id)) id) (thing-line (web-thing w id)))))))
@title{Everything we make}
@(for/list ([c (web-clusters w)])
   (list (section #:tag (cluster-id c) (cluster-title c)) (para (cluster-line c)) (things (cluster-own c))))
See @secref["git"] and @secref["not-there"].
