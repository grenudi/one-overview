#lang scribble/manual
@(require scribble/core racket/list)
@(define things
   '(("argenv" "https://github.com/argenv-opencommons/argenv" "a program's arguments and environment, declared once")
     ("tad" "https://github.com/creation-guidelines/tad-engine" "a database as text files in git, every row checked")
     ("ikb" "https://github.com/grenudi/ideal-knowledge-base" "records into a base by its own commands")))
@(define (thing-row t) (list (hyperlink (second t) (first t)) (third t)))
@title[#:tag "data"]{Data and knowledge}
Tools that keep what we know. See @secref["stands"] and @secref["missing-section"].

@tabular[#:sep @hspace[2] #:row-properties '(bottom-border ()) (cons (list @bold{Tool} @bold{What it is for}) (map thing-row things))]

@section[#:tag "stands"]{What stands on what}
@verbatim|{
```mermaid
flowchart TD
  ikb -->|built with| tad
  tad -->|built with| argenv
```
}|
