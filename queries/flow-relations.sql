-- What each step of a flow does to the next.
-- --of  string  the flow (tad q flows)
SELECT
  t."from",
  t.kind,
  t."to"
FROM
  flow_ties t
  JOIN flow_kinds k ON k.id = t.kind
WHERE
  t.flow = $of
ORDER BY
  t."from",
  k.seq,
  t."to";
