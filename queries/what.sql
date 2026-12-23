-- What a thing is, where its home is, what it uses and what uses it: for whoever looks for the owner of something. The
-- owner is named by the home itself (the **Owner** line of its AGENTS.md).
-- --name  string  its name, or part of it, or of its repository
WITH
  uses AS (
    SELECT
      "from",
      kind,
      "to"
    FROM
      seen_relations
    UNION
    SELECT
      "from",
      kind,
      "to"
    FROM
      relations
  )
SELECT
  t.id,
  s.line,
  t."group",
  t.sort,
  t.standing,
  'https://github.com/'
  || t.repo
  || coalesce(
    '/tree/HEAD/'
    || t.path, ''
  ) AS home,
  s.fork_of,
  (
    SELECT
      string_agg(
        kind
        || ' '
        || "to",
        ', '
        ORDER BY
          kind,
          "to"
      )
    FROM
      uses
    WHERE
      "from" = t.id
  ) AS uses,
  (
    SELECT
      string_agg(
        "from"
        || ' ('
        || kind
        || ')',
        ', '
        ORDER BY
          "from"
      )
    FROM
      uses
    WHERE
      "to" = t.id
  ) AS used_by
FROM
  things_made t
  LEFT JOIN seen_things s ON s.thing = t.id
WHERE
  contains(lower(
    t.id
    || ' '
    || t.repo
  ), lower($name))
ORDER BY
  t.id <> lower($name),
  t.id;
