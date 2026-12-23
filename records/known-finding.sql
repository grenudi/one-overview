-- Say how a finding of the web's judgements stands: right as it is, or to change (what was said of it before is replaced).
-- --judgement   string  the judgement that found it (docs/web/judgements.md)
-- --from        string  the thing its link begins at
-- --to          string  the thing its link leads to
-- --stands      string  right (seen, and good as it is) or to-change
-- --why         string  the reason, for somebody who meets the finding later
-- --tracked-at  string? where the change is tracked: a repository and its item
-- --said-on     date = today  when it was said
DELETE FROM known_findings
WHERE
  judgement = $judgement
  AND "from" = $from
  AND "to" = $to;

INSERT INTO
  known_findings (
    judgement,
    "from",
    "to",
    stands,
    why,
    tracked_at,
    said_on
  )
VALUES
  (
    $judgement,
    $from,
    $to,
    $stands,
    $why,
    $tracked_at,
    $said_on
  );
