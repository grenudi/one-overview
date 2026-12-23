-- Say how one thing uses another, where no file of either home states it (built with, follows, workflows and packages taken
-- are read from the homes by `overview gather`: never typed).
-- --from  string  the thing that uses (tad q what --name NAME)
-- --kind  string  built-with, builds, runs or ships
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
