-- Every step of a flow as a node of its web.
-- --of  string  the flow (tad q flows)
SELECT
  s.id,
  s.name,
  '' AS line,
  k.title AS sort,
  s.nature,
  coalesce(s.note, '') AS note,
  NULL AS home,
  '' AS site
FROM
  flow_steps s
  JOIN kinds k ON k.id = s.nature
WHERE
  s.flow = $of
ORDER BY
  s.id;
