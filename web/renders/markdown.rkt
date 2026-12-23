#lang racket/base
;; The pieces of a page in GitHub's Markdown. It knows Markdown and nothing of what the page is about.
(require racket/contract/base racket/string)
(provide (contract-out
          [md-text (-> string? string?)]
          [md-link (-> string? string? string?)]
          [md-image (-> string? string? string?)]
          [md-table (-> (listof string?) (listof (listof string?)) string?)]
          [md-links (-> string? (listof string?))]))

;; Words from elsewhere, so that they are read as words: nothing in them is a link, markup or the edge of a table's cell.
(define (md-text words) (regexp-replace* #px"[\\\\`*_\\[\\]<>|]" (string-normalize-spaces words) "\\\\&"))

(define (md-link words to) (format "[~a](~a)" (md-text words) to))
(define (md-image says file) (string-append "!" (md-link says file)))

;; The cells are Markdown already.
(define (md-table heads rows)
  (define (line cells) (string-append "| " (string-join cells " | ") " |"))
  (string-join (list* (line heads) (line (map (lambda (_) "---") heads)) (map line rows)) "\n"))

;; Every target a page links to or shows.
(define (md-links page) (map cadr (regexp-match* #px"(?<!\\\\)\\]\\(([^)\\s]+)\\)" page #:match-select values)))
