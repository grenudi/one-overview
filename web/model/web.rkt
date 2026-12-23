#lang racket/base
;; The web of relations: things, the relations between them, and the clusters they lie in.
;; It knows no file, no database and no picture. A web is whole by construction: what names a thing or a kind that is not
;; there, ties a thing to itself, or gathers nothing is refused.
(require racket/contract/base racket/list racket/set)

;; What a relation can be: what it says along its arrow, and what that means in a line.
(struct kind (id says means) #:transparent)
;; name: what people read; note: what is worth saying of how it stands, or nothing; site: the web page it has, or nothing
(struct thing (id name line sort nature note home site) #:transparent)
;; How one thing uses another, in one way or several.
(struct relation (from to ties) #:transparent)
;; count: how many relations of the things themselves a tie stands for (1 when it is one of them)
(struct tie (kind count) #:transparent)
;; own: the members whose first cluster this is; members: these and the ones that lie in it too
(struct cluster (id title line own members) #:transparent)
(struct web (kinds things relations clusters) #:transparent)

(define (make-web kinds things relations clusters)
  (define (refuse why what) (raise-arguments-error 'make-web why "in" what))
  (define (refuse-twice ids why) (let ([twice (check-duplicates ids)]) (when twice (refuse why twice))))
  (define (known-in ids what)
    (define known (list->set ids))
    (lambda (id where)
      (unless (set-member? known id)
        (raise-arguments-error 'make-web (string-append what " is named that is not in the web") "name" id "named by" where))))
  (define must-be-a-thing (known-in (map thing-id things) "a thing"))
  (define must-be-a-kind (known-in (map kind-id kinds) "a kind"))
  (refuse-twice (map kind-id kinds) "two kinds have one name")
  (refuse-twice (map thing-id things) "two things have one name")
  (refuse-twice (map cluster-id clusters) "two clusters have one name")
  (for ([r (in-list relations)])
    (must-be-a-thing (relation-from r) r)
    (must-be-a-thing (relation-to r) r)
    (for ([t (in-list (relation-ties r))]) (must-be-a-kind (tie-kind t) r))
    (when (equal? (relation-from r) (relation-to r)) (refuse "a thing is tied to itself" r)))
  (for ([c (in-list clusters)])
    (when (null? (cluster-members c)) (refuse "a cluster has no members" (cluster-id c)))
    (refuse-twice (cluster-members c) "a cluster has a member twice")
    (unless (subset? (cluster-own c) (cluster-members c)) (refuse "a cluster's own thing is not its member" (cluster-id c)))
    (for ([id (in-list (cluster-members c))]) (must-be-a-thing id (cluster-id c))))
  (web kinds things relations clusters))

(define ((finder of id-of who why) w id)
  (or (findf (lambda (one) (equal? (id-of one) id)) (of w)) (raise-arguments-error who why "name" id)))
(define web-thing (finder web-things thing-id 'web-thing "no thing of that name"))
(define web-cluster (finder web-clusters cluster-id 'web-cluster "no cluster of that name"))
(define web-kind (finder web-kinds kind-id 'web-kind "no kind of that name"))

(define id/c (and/c string? (not/c "")))
(provide
 (contract-out
  [struct kind ([id id/c] [says id/c] [means id/c])]
  [struct thing ([id id/c] [name id/c] [line string?] [sort string?] [nature string?] [note string?] [home (or/c string? #f)] [site string?])]
  [struct relation ([from id/c] [to id/c] [ties (non-empty-listof tie?)])]
  [struct tie ([kind id/c] [count exact-positive-integer?])]
  [struct cluster ([id id/c] [title string?] [line string?] [own (listof id/c)] [members (listof id/c)])]
  [web? (-> any/c boolean?)]
  [web-kinds (-> web? (listof kind?))]
  [web-things (-> web? (listof thing?))]
  [web-relations (-> web? (listof relation?))]
  [web-clusters (-> web? (listof cluster?))]
  [make-web (-> (listof kind?) (listof thing?) (listof relation?) (listof cluster?) web?)]
  [web-thing (-> web? id/c thing?)]
  [web-cluster (-> web? id/c cluster?)]
  [web-kind (-> web? id/c kind?)]))
