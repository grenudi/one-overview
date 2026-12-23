-- Which thing lies in which group: its own, and any second one it lies in too. One row per thing and group.
SELECT
  g.id,
  g.title,
  g.line,
  m.thing,
  m.own
FROM
  groups g
  JOIN (
    SELECT
      "group",
      id AS thing,
      true AS own
    FROM
      things_made
    UNION ALL
    SELECT
      "group",
      thing,
      false AS own
    FROM
      also_in
  ) m ON m."group" = g.id
ORDER BY
  g.seq,
  m.thing;
