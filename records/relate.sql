-- Say how one thing uses another, where no file of either home states it. What `overview gather` reads from the homes is never
-- typed (DESIGN.md, "The ties").
-- --from  string  the thing that uses (tad q what --name NAME)
-- --kind  string  built-with, builds, runs, ships or knows
-- --to    string  the thing used
-- --why   string  how it is known, in a few words
DELETE FROM relations
WHERE
  "from" = $from
  AND kind = $kind
  AND "to" = $to;

INSERT INTO
  relations ("from", kind, "to", why)
VALUES
  ($from, $kind, $to, $why);
