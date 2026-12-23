#lang racket/base
;; a-tool-needs-no-bundle, asked of the ties: does a tool need a thing that only puts tools into somebody's hands?
(require racket/contract/base "../model/web.rkt" "judgement.rkt")
(provide (contract-out [tool-on-bundle judgement?]))

(define (needs-of-tools w r) (filter (lambda (one) (tool? w r (relation-from one))) (needs w r)))

(define tool-on-bundle
  (judgement
   "tool-on-bundle" "A tool that needs a bundle" "a-tool-needs-no-bundle" "principles"
   "A bundle may depend on tools, never a tool on a bundle. A library is a tool here: it does one job and can be used alone."
   'broken "The principle says it in these words. A knowledge base kept beside a tool is no need of the tool, and is not counted."
   needs-of-tools
   (lambda (w r)
     (for/list ([one (in-list (needs-of-tools w r))] #:when (bundle? w r (relation-to one)))
       (sign (list one)
             (string-append (in-words w one) ", a bundle: whoever wants the tool takes all of the bundle with it.")
             "Take the bundle away: does the tool still build, run and pass its tests? If not, what it takes from the bundle wants a home of its own.")))))
