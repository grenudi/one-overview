#lang racket/base
;; The web of relations: things, the relations between them, and the clusters they lie in.
;; It knows no file, no database and no picture. A web is whole by construction: what names a thing that is not there, ties
;; a thing to itself, or gathers nothing is refused.
(require racket/contract/base racket/list racket/set)

;; name: what people read; note: what is worth saying of how it stands, or nothing
(struct thing (id name line sort nature note home) #:transparent)
;; count: how many relations of the things themselves this one stands for (1 when it is one of them)
(struct relation (from kind says to count) #:transparent)
;; own: the members whose first cluster this is; members: these and the ones that lie in it too
(struct cluster (id title line own members) #:transparent)
(struct web (things relations clusters) #:transparent)

(define (make-web things relations clusters)
  (define (refuse why what) (raise-arguments-error 'make-web why "in" what))
  (define (refuse-twice ids why) (let ([twice (check-duplicates ids)]) (when twice (refuse why twice))))
  (define known (list->set (map thing-id things)))
  (define (must-be-known id where)
    (unless (set-member? known id)
      (raise-arguments-error 'make-web "a thing is named that is not in the web" "name" id "named by" where)))
  (refuse-twice (map thing-id things) "two things have one name")
  (refuse-twice (map cluster-id clusters) "two clusters have one name")
  (for ([r (in-list relations)])
    (must-be-known (relation-from r) r)
    (must-be-known (relation-to r) r)
    (when (equal? (relation-from r) (relation-to r)) (refuse "a thing is tied to itself" r)))
  (for ([c (in-list clusters)])
    (when (null? (cluster-members c)) (refuse "a cluster has no members" (cluster-id c)))
    (refuse-twice (cluster-members c) "a cluster has a member twice")
    (unless (subset? (cluster-own c) (cluster-members c)) (refuse "a cluster's own thing is not its member" (cluster-id c)))
    (for ([id (in-list (cluster-members c))]) (must-be-known id (cluster-id c))))
  (web things relations clusters))

(define (web-thing w id)
  (or (findf (lambda (t) (equal? (thing-id t) id)) (web-things w))
      (raise-arguments-error 'web-thing "no thing of that name" "name" id)))

(define (web-cluster w id)
  (or (findf (lambda (c) (equal? (cluster-id c) id)) (web-clusters w))
      (raise-arguments-error 'web-cluster "no cluster of that name" "name" id)))

;; The kinds of relation in a web, each once, in the order they come.
(define (web-kinds w) (remove-duplicates (map relation-kind (web-relations w))))

(define id/c (and/c string? (not/c "")))
(provide
 (contract-out
  [struct thing ([id id/c] [name id/c] [line string?] [sort string?] [nature string?] [note string?] [home (or/c string? #f)])]
  [struct relation ([from id/c] [kind id/c] [says string?] [to id/c] [count exact-positive-integer?])]
  [struct cluster ([id id/c] [title string?] [line string?] [own (listof id/c)] [members (listof id/c)])]
  [web? (-> any/c boolean?)]
  [web-things (-> web? (listof thing?))]
  [web-relations (-> web? (listof relation?))]
  [web-clusters (-> web? (listof cluster?))]
  [web-kinds (-> web? (listof id/c))]
  [make-web (-> (listof thing?) (listof relation?) (listof cluster?) web?)]
  [web-thing (-> web? id/c thing?)]
  [web-cluster (-> web? id/c cluster?)]))
