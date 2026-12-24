-- The front page, in Markdown: the top drawing, one box per group, then the groups with every thing in them. The arrows are
-- counted from the things' own relations, and a box names the three things most related to others. One row per block, in
-- order; the page is the md column (written by `ikb compose`).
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
  ),
  across AS (
    SELECT
      a."group" AS up,
      b."group" AS down,
      u.kind = 'follows' AS keeps_records,
      count(*) AS n
    FROM
      uses u
      JOIN things_made a ON a.id = u."from"
      JOIN things_made b ON b.id = u."to"
    WHERE
      a."group" <> b."group"
      AND u.kind NOT IN ('ships', 'knows', 'released-with')
    GROUP BY ALL
  ),
  ranked AS (
    SELECT
      t.id,
      t."group",
      row_number() OVER (
        PARTITION BY
          t."group"
        ORDER BY
          t.standing <> 'active',
          (
            SELECT
              count(*)
            FROM
              uses
            WHERE
              "to" = t.id
          ) DESC,
          (
            SELECT
              count(*)
            FROM
              uses
            WHERE
              "from" = t.id
          ) DESC,
          t.id
      ) AS place
    FROM
      things_made t
  ),
  boxes AS (
    SELECT
      g.id,
      g.seq,
      g.title,
      string_agg(
        r.id,
        ', '
        ORDER BY
          r.place
      ) AS first_things
    FROM
      groups g
      JOIN ranked r ON r."group" = g.id
      AND r.place <= 3
    GROUP BY ALL
  ),
  named AS (
    SELECT
      t."group",
      string_agg(
        '['
        || t.id
        || '](https://github.com/'
        || t.repo
        || coalesce(
          '/tree/HEAD/'
          || t.path, ''
        )
        || ')',
        ', '
        ORDER BY
          t.standing <> 'active',
          t.id
      ) AS things
    FROM
      things_made t
    GROUP BY
      t."group"
  )
SELECT
  1 AS ord,
  '<!-- Written by `ikb compose` from the rows: change those, not this page. -->'
  || chr(10)
  || chr(10)
  || '# Everything we make'
  || chr(10)
  || chr(10)
  || (
    SELECT
      '**[Open it to zoom and click]('
      || site
      || ')**'
    FROM
      seen_things
    WHERE
      thing = 'one-overview'
  )
  || chr(10)
  || chr(10)
  || (
    SELECT
      count(*)
    FROM
      things_made
  )
  || ' things in '
  || (
    SELECT
      count(*)
    FROM
      groups
  )
  || ' groups, as their homes described them on '
  || (
    SELECT
      max(observed)
    FROM
      seen_things
  )
  || '.'
  || chr(10) AS md
UNION ALL
SELECT
  2,
  repeat(chr(96), 3)
  || 'mermaid'
  || chr(10)
  || 'flowchart LR'
  || chr(10)
  || (
    SELECT
      string_agg(
        '  '
        || id
        || '["<b>'
        || title
        || '</b><br/>'
        || first_things
        || '"]',
        chr(10)
        ORDER BY
          seq
      )
    FROM
      boxes
  )
  || chr(10)
  || (
    SELECT
      string_agg(
        '  '
        || up
        || CASE
          WHEN keeps_records THEN ' -.->|records '
          ELSE ' -->|'
        END
        || n
        || '| '
        || down,
        chr(10)
        ORDER BY
          up,
          down,
          keeps_records
      )
    FROM
      across
  )
  || chr(10)
  || repeat(chr(96), 3)
  || chr(10)
UNION ALL
SELECT
  3,
  'A plain arrow says that things in one group are built with things in the other, or run them. A dotted one says only that they keep their records the way ideal-knowledge-base lays down. The number counts how many times. A box names up to three of its things, those with the most ties; all of them are below, and each group''s page draws them. [The same as a web](docs/web/README.md), where every link says what it means.'
  || chr(10)
UNION ALL
SELECT
  4,
  string_agg(
    '## ['
    || g.title
    || '](docs/web/group-'
    || g.id
    || '.md)'
    || chr(10)
    || chr(10)
    || g.line
    || chr(10)
    || chr(10)
    || n.things
    || chr(10),
    chr(10)
    ORDER BY
      g.seq
  )
FROM
  groups g
  JOIN named n ON n."group" = g.id
UNION ALL
SELECT
  5,
  '## Not worked on now'
  || chr(10)
  || chr(10)
  || (
    SELECT
      count(*)
    FROM
      resting
  )
  || ' older public repositories are [listed on their own page](docs/composed/resting.md).'
  || chr(10)
ORDER BY
  ord;
