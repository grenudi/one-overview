-- The page of the public repositories nobody works on now, by why they rest. The page is the md column (`ikb compose`).
WITH
  rows_of AS (
    SELECT
      r.why,
      r.repo,
      '| ['
      || r.repo
      || '](https://github.com/'
      || r.repo
      || ') | '
      || replace(coalesce(s.line, ''), '|', '\|')
      || coalesce(
        ' (fork of ['
        || s.fork_of
        || '](https://github.com/'
        || s.fork_of
        || '))',
        ''
      )
      || ' |' AS line
    FROM
      resting r
      LEFT JOIN seen_resting s ON s.repo = r.repo
  )
SELECT
  1 AS ord,
  '' AS why,
  '<!-- Written by `ikb compose` from the rows: change those, not this page. -->'
  || chr(10)
  || chr(10)
  || '# Not worked on now'
  || chr(10)
  || chr(10)
  || 'Public repositories that stay as they are, by the reason. [What we do work on](../../OVERVIEW.md)'
  || chr(10) AS md
UNION ALL
SELECT
  2,
  why,
  '## '
  || upper(why[1])
  || why[2:]
  || chr(10)
  || chr(10)
  || '| Repository | Its own words |'
  || chr(10)
  || '|---|---|'
  || chr(10)
  || string_agg(
    line,
    chr(10)
    ORDER BY
      lower(repo)
  )
  || chr(10)
FROM
  rows_of
GROUP BY
  why
ORDER BY
  ord,
  why;
