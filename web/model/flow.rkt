#lang racket/base
;; A flow: a web whose things are the steps from a wish to something observed, and whose clusters are their natures.
(require racket/contract/base "web.rkt")
(provide (contract-out [struct flow ([id string?] [title string?] [line string?] [read-from string?] [web web?])]))
;; read-from: what its steps were read from, and when.
(struct flow (id title line read-from web) #:transparent)
