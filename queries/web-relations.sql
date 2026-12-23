-- Every relation between our things, read from the homes or said here, with what its kind says along the arrow.
SELECT
  r."from",
  r.kind,
  k.says,
  r."to"
FROM
  (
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
  ) r
  JOIN relation_kinds k ON k.id = r.kind
ORDER BY
  k.seq,
  r."from",
  r."to";
