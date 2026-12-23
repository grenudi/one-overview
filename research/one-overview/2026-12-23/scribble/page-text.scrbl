#lang scribble/text
@(require json racket/port racket/list)
@(define (rows f) (with-input-from-file f (lambda () (port->list read-json))))
@(define things (rows "things.json"))
@(define rels (rows "rel.json"))
@(define ids (map (lambda (t) (hash-ref t 'id)) things))
@(define (link id) (unless (member id ids) (error 'link "no thing named ~a" id)) (list "[" id "](#" id ")"))
# Data and knowledge

Tools that keep what we know. Everything here stands on @link["argenv"].

| Tool | What it is for |
|---|---|
@add-newlines[(for/list ([t things]) @list{| [@(hash-ref t 'id)](@(hash-ref t 'home)) | @(hash-ref t 'line) |})]

```mermaid
flowchart TD
@add-newlines[(for/list ([r rels]) @list{  @(hash-ref r 'from) -->|@(hash-ref r 'kind)| @(hash-ref r 'to)})]
```
