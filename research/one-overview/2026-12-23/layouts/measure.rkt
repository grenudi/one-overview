#lang racket/base
;; What each layout with each way of running links makes of a web: the links that run over a third thing, the links that
;; cross, and the time it took. From the repository's root, with tad on PATH:
;;   racket research/one-overview/2026-12-23/layouts/measure.rkt [groups,everything,GROUP,...]
(require racket/list racket/string)
(define (from file name) (dynamic-require (build-path (current-directory) "web" file) name))
(define w ((from "sources/tad.rkt" 'read-web) (current-directory)))
(define (level id) (cons id ((from "views/levels.rkt" 'around-cluster) w id)))
(define levels
  (append (list (cons "groups" ((from "views/levels.rkt" 'as-clusters) w)) (cons "everything" w))
          (map (lambda (c) (level ((from "model/web.rkt" 'cluster-id) c))) ((from "model/web.rkt" 'web-clusters) w))
          (map (lambda (f) (cons ((from "model/flow.rkt" 'flow-id) f) ((from "model/flow.rkt" 'flow-web) f)))
               ((from "sources/tad.rkt" 'read-flows) (current-directory)))))
(define (size t) (cons (+ 22 (inexact->exact (ceiling (* 7.4 (string-length ((from "model/web.rkt" 'thing-name) t)))))) 30))
(define layouts
  (list (cons "web" ((from "layout/sprung.rkt" 'sprung) 1.6 110)) (cons "web-high" ((from "layout/sprung.rkt" 'sprung) 0.75 115))
        (cons "layers" (from "layout/layers.rkt" 'layers)) (cons "columns" (from "layout/columns.rkt" 'columns))))
(define routers
  (for/list ([name (in-list '(curved straight lanes))]) (cons name (from (format "layout/~a.rkt" name) name))))
(define (timed thunk)
  (define t0 (current-inexact-milliseconds))
  (define value (thunk))
  (values value (round (inexact->exact (- (current-inexact-milliseconds) t0)))))

(define wanted (vector->list (current-command-line-arguments)))
(for ([l (in-list levels)] #:when (or (null? wanted) (member (car l) (string-split (car wanted) ","))))
  (printf "~a:\n" (car l))
  (for ([lay (in-list layouts)])
    (define-values (p laid) (timed (lambda () ((cdr lay) (cdr l) size))))
    (when p
      (printf "  ~a ~a ms" (car lay) laid)
      (for ([router (in-list routers)])
        (define-values (runs ran) (timed (lambda () ((cdr router) p))))
        (printf " | ~a wrong ~a cross ~a ~a ms" (car router) (length ((from "layout/path.rkt" 'misleading) p runs))
                ((from "layout/path.rkt" 'crossings) p runs) ran))
      (newline)
      (flush-output))))
