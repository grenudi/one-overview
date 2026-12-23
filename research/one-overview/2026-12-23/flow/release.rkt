#lang racket/base
;; The trial of a flow drawn by the seven natures: how an Arch package of ours reaches a user. Each step is a thing with a
;; nature, each nature a column, and time runs down. The steps are typed here from the conveyor's arch-release.yml and
;; arch-repository.yml and arch-repository's own repos.yml, read on 2026-12-23. Drawn by web/'s renderer, on a layout of its own:
;;   racket research/one-overview/2026-12-23/flow/release.rkt > research/one-overview/2026-12-23/flow/release.svg
(require racket/list racket/runtime-path
         "../../../../web/model/web.rkt" "../../../../web/layout/geometry.rkt" "../../../../web/layout/spring.rkt"
         (except-in "../../../../web/layout/scene.rkt" cluster-room) "../../../../web/renders/svg.rkt")

(define columns '(("actor" "Someone who acts") ("intent" "A wish") ("thing-that-runs" "Runs") ("thing-at-rest" "At rest") ("place" "A place") ("evidence" "Observed")))

;; row, name, nature, note
(define steps
  '((0 "who makes the release?" "actor" "the conveyor does not say")
    (0 "the PKGBUILD" "intent" "")
    (1 "build, in a clean Arch" "thing-that-runs" "")
    (2 "the packages, unsigned" "thing-at-rest" "")
    (2 "their sha256 list" "evidence" "")
    (3 "the project's release" "place" "")
    (4 "every six hours" "intent" "")
    (4 "take and check" "thing-that-runs" "")
    (5 "sign" "thing-that-runs" "")
    (5 "the signatures" "evidence" "")
    (6 "publish, if all verify" "thing-that-runs" "")
    (7 "[grenudi], as served" "place" "")
    (8 "install, as a user would" "thing-that-runs" "")
    (9 "the version installed" "evidence" "")))

(define kinds
  (list (kind "starts" "starts" "The other runs because of it.")
        (kind "makes" "makes" "The other is there because of it.")
        (kind "goes-to" "goes to" "It is kept there from then on.")
        (kind "is-read-by" "is read by" "The other cannot do its work without it.")))

(define flow
  '(("who makes the release?" "starts" "build, in a clean Arch")
    ("the PKGBUILD" "is-read-by" "build, in a clean Arch")
    ("build, in a clean Arch" "makes" "the packages, unsigned")
    ("build, in a clean Arch" "makes" "their sha256 list")
    ("the packages, unsigned" "goes-to" "the project's release")
    ("their sha256 list" "goes-to" "the project's release")
    ("every six hours" "starts" "take and check")
    ("the project's release" "is-read-by" "take and check")
    ("take and check" "starts" "sign")
    ("sign" "makes" "the signatures")
    ("sign" "starts" "publish, if all verify")
    ("the signatures" "is-read-by" "publish, if all verify")
    ("publish, if all verify" "makes" "[grenudi], as served")
    ("publish, if all verify" "starts" "install, as a user would")
    ("[grenudi], as served" "is-read-by" "install, as a user would")
    ("install, as a user would" "makes" "the version installed")))

(define w
  (make-web kinds
            (for/list ([s (in-list steps)]) (thing (second s) (second s) "" "step" (third s) (fourth s) #f ""))
            (for/list ([f (in-list flow)]) (relation (first f) (third f) (list (tie (second f) 1))))
            (for/list ([c (in-list columns)])
              (define mine (for/list ([s (in-list steps)] #:when (equal? (third s) (first c))) (second s)))
              (cluster (first c) (second c) "" mine mine))))

(define look (sizes w #:say-links? #t))
(define placed-by-time
  (placed w (for/hash ([s (in-list steps)])
              (define size ((measure-thing look) (web-thing w (second s))))
              (define column (index-where columns (lambda (c) (equal? (first c) (third s)))))
              (values (second s) (box-at (point (* 285 column) (* 95 (first s))) (car size) (cdr size))))))

(display (scene->svg (place-words placed-by-time look) #:name "release" #:clusters (map first columns)))
