-- One group's page, in Markdown: its drawing, then every thing in it with its line, its home and what it uses. One row per
-- block, in order; the page is the md column (written by `ikb compose`).
-- --of  string  the group's id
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
  words AS (
    SELECT
      *
    FROM
      (
        VALUES
          ('built-with', 'built with', '-->', 1),
          ('builds', 'builds', '-.->', 2),
          ('runs', 'runs', '-.->', 3),
          (
            'calls-workflows',
            'calls the workflows of',
            '-.->',
            4
          ),
          ('ships', 'ships', '==>', 5),
          ('follows', 'follows', '--o', 6)
      ) AS w (kind, said, arrow, seq)
  ),
  things AS (
    SELECT
      t.id,
      t.standing,
      t."group",
      s.title AS sort,
      s.kind AS nature,
      seen.fork_of,
      replace(coalesce(seen.line, 'not known yet'), '|', '\|') AS line,
      'https://github.com/'
      || t.repo
      || coalesce(
        '/tree/HEAD/'
        || t.path, ''
      ) AS home,
      replace(t.id, '-', '_') AS node
    FROM
      things_made t
      JOIN sorts s ON s.id = t.sort
      LEFT JOIN seen_things seen ON seen.thing = t.id
  ),
  drawn AS (
    SELECT
      id,
      node,
      node
      || CASE nature
        WHEN 'place' THEN '[("'
        || id
        || '")]'
        WHEN 'intent' THEN '(["'
        || id
        || '"])'
        WHEN 'evidence' THEN '[/"'
        || id
        || '"/]'
        ELSE '["'
        || id
        || '"]'
      END AS shape
    FROM
      things
  ),
  here AS (
    SELECT
      *
    FROM
      things
    WHERE
      "group" = $of
  ),
  inside AS (
    SELECT
      a.node
      || ' '
      || w.arrow
      || CASE w.kind
        WHEN 'built-with' THEN ' '
        ELSE '|'
        || w.said
        || '| '
      END
      || b.node AS edge
    FROM
      uses u
      JOIN words w USING (kind)
      JOIN here a ON a.id = u."from"
      JOIN here b ON b.id = u."to"
  ),
  outward AS (
    SELECT
      u."to" AS thing,
      w.said,
      w.arrow,
      w.seq,
      count(*) AS n,
      any_value(a.node) AS only_node
    FROM
      uses u
      JOIN words w USING (kind)
      JOIN here a ON a.id = u."from"
      JOIN things b ON b.id = u."to"
    WHERE
      b."group" <> $of
    GROUP BY ALL
  ),
  used AS (
    SELECT
      u."from" AS id,
      string_agg(
        w.said
        || ' '
        || u."to",
        ', '
        ORDER BY
          w.seq,
          u."to"
      ) AS says
    FROM
      uses u
      JOIN words w USING (kind)
    GROUP BY
      u."from"
  )
SELECT
  1 AS ord,
  '<!-- Written by `ikb compose` from the rows: change those, not this page. -->'
  || chr(10)
  || chr(10)
  || '# '
  || g.title
  || chr(10)
  || chr(10)
  || g.line
  || ' [The whole map](../../../OVERVIEW.md)'
  || chr(10) AS md
FROM
  groups g
WHERE
  g.id = $of
UNION ALL
SELECT
  2,
  repeat(chr(96), 3)
  || 'mermaid'
  || chr(10)
  || 'flowchart LR'
  || chr(10)
  || '  subgraph this["'
  || (
    SELECT
      title
    FROM
      groups
    WHERE
      id = $of
  )
  || '"]'
  || chr(10)
  || (
    SELECT
      string_agg(
        '    '
        || d.shape,
        chr(10)
        ORDER BY
          d.id
      )
    FROM
      drawn d
      JOIN here USING (id)
  )
  || chr(10)
  || '  end'
  || chr(10)
  || coalesce(
    (
      SELECT
        string_agg(
          '  '
          || edge,
          chr(10)
          ORDER BY
            edge
        )
      FROM
        inside
    )
    || chr(10),
    ''
  )
  || coalesce(
    (
      SELECT
        string_agg(
          '  '
          || d.shape,
          chr(10)
          ORDER BY
            d.id
        )
      FROM
        drawn d
      WHERE
        d.id IN (
          SELECT
            thing
          FROM
            outward
        )
    )
    || chr(10),
    ''
  )
  || coalesce(
    (
      SELECT
        string_agg(
          '  '
          || CASE o.n
            WHEN 1 THEN o.only_node
            ELSE 'this'
          END
          || ' '
          || o.arrow
          || CASE
            WHEN o.n > 1 THEN '|'
            || o.said
            || ' by '
            || o.n
            || '| '
            WHEN o.said = 'built with' THEN ' '
            ELSE '|'
            || o.said
            || '| '
          END
          || d.node,
          chr(10)
          ORDER BY
            o.thing,
            o.seq
        )
      FROM
        outward o
        JOIN drawn d ON d.id = o.thing
    )
    || chr(10),
    ''
  )
  || repeat(chr(96), 3)
  || chr(10)
UNION ALL
SELECT
  3,
  'A plain arrow reads "is built with". A box is a program, a library or a package; a drum is a place, such as a repository; a rounded box is a rule or an idea; a slanted box is a study.'
  || CASE
    WHEN EXISTS (
      SELECT
        1
      FROM
        outward
      WHERE
        n > 1
    ) THEN ' An arrow from the whole frame counts how many things in it use what it points to.'
    ELSE ''
  END
  || chr(10)
UNION ALL
SELECT
  4,
  '| Thing | What it is for | Sort | Uses |'
  || chr(10)
  || '|---|---|---|---|'
  || chr(10)
  || string_agg(
    '| ['
    || h.id
    || ']('
    || h.home
    || ') | '
    || h.line
    || ' | '
    || h.sort
    || CASE h.standing
      WHEN 'active' THEN ''
      WHEN h.sort THEN ''
      ELSE ', '
      || h.standing
    END
    || coalesce(
      ' of ['
      || h.fork_of
      || '](https://github.com/'
      || h.fork_of
      || ')',
      ''
    )
    || ' | '
    || coalesce(u.says, '')
    || ' |',
    chr(10)
    ORDER BY
      h.standing <> 'active',
      h.id
  )
FROM
  here h
  LEFT JOIN used u ON u.id = h.id
ORDER BY
  ord;
