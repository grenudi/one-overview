-- The natures of a flow's steps as its columns, in their order. One row per nature and step.
-- --of  string  the flow (tad q flows)
SELECT
  c.nature AS id,
  c.title,
  k.what AS line,
  s.id AS thing,
  true AS own
FROM
  flow_columns c
  JOIN flow_steps s ON s.nature = c.nature
  JOIN kinds k ON k.id = c.nature
WHERE
  s.flow = $of
ORDER BY
  c.seq,
  s.id;
