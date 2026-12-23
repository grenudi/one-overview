#lang racket/base
;; Which pictures there are: what is shown, at which level of detail, and whether each link speaks. It draws nothing itself.
(require racket/contract/base
         "../model/web.rkt" "../views/levels.rkt" "../layout/scene.rkt" "../renders/svg.rkt")
(provide (contract-out
          [picture-of-groups (-> web? string?)]
          [picture-of-groups-wide (-> web? string?)]
          [picture-of-everything (-> web? string?)]
          [picture-around-group (-> web? string? string?)]
          [picture-around-thing (-> web? string? string?)]))

(define (drawn name whole shown detail #:say-links? [say-links? #t])
  (scene->svg (compose-scene shown (sizes shown #:say-links? say-links?) detail)
              #:name name
              #:clusters (map cluster-id (web-clusters whole))))

(define (picture-of-groups w) (drawn "groups" w (as-clusters w) 'groups))
(define (picture-of-groups-wide w) (drawn "groups-wide" w (as-clusters w) 'groups-wide))
(define (picture-of-everything w) (drawn "everything" w w 'everything #:say-links? #f))
(define (picture-around-group w id) (drawn (string-append "group-" id) w (around-cluster w id) 'near))
(define (picture-around-thing w id) (drawn (string-append "thing-" id) w (around-thing w id) 'near))
