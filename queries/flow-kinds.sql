-- The kinds of tie between two steps of a flow: what each says along its arrow, and what it means in a line.
SELECT
  id,
  says,
  means
FROM
  flow_kinds
ORDER BY
  seq;
