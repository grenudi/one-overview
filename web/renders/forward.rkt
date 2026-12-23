#lang racket/base
;; A page that is somewhere else now, and takes its reader there.
(require racket/contract/base xml)
(provide (contract-out [forward-page (-> string? string?)]))

(define (forward-page to)
  (string-append
   "<!DOCTYPE html>\n"
   (xexpr->string
    `(html ((lang "en"))
           (head () (meta ((charset "utf-8"))) (meta ((http-equiv "refresh") (content ,(string-append "0; url=" to)))) (title () "Moved"))
           (body () (a ((href ,to)) "This page has moved."))))
   "\n"))
