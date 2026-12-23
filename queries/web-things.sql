-- Every thing we make as a node of the web: what it is, where its home is, the shape its nature gives it, and a note when
-- it is not simply worked on.
SELECT
  t.id,
  t.id AS name,
  coalesce(seen.line, '') AS line,
  s.title AS sort,
  s.kind AS nature,
  CASE t.standing
    WHEN 'active' THEN ''
    WHEN 'idea' THEN ''
    ELSE t.standing
  END AS note,
  'https://github.com/'
  || t.repo
  || coalesce(
    '/tree/HEAD/'
    || t.path, ''
  ) AS home,
  coalesce(seen.site, '') AS site
FROM
  things_made t
  JOIN sorts s ON s.id = t.sort
  LEFT JOIN seen_things seen ON seen.thing = t.id
ORDER BY
  t.id;
