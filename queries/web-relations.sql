-- Every relation between our things, read from the homes or said here.
SELECT
  r."from",
  r.kind,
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
  r."from",
  k.seq,
  r."to";
