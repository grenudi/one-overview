-- What the judgements read the web by: which sorts of thing are a tool or a bundle to the canon, and which kinds of tie are
-- a need. One row per name and role.
SELECT
  role,
  title AS name
FROM
  sorts
WHERE
  role IS NOT NULL
UNION ALL
SELECT
  'need' AS role,
  id AS name
FROM
  relation_kinds
WHERE
  need
ORDER BY
  role,
  name;
