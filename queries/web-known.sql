-- What was said of findings: right as they are, or to change, with why, since when and where that is tracked.
SELECT
  judgement,
  "from",
  "to",
  stands,
  why,
  tracked_at,
  CAST(said_on AS VARCHAR) AS said_on
FROM
  known_findings
ORDER BY
  judgement,
  "from",
  "to";
