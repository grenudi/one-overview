-- Say that a thing lies in a second group too: the circles of both are drawn around it.
-- --thing  string  the thing (tad q what --name NAME)
-- --group  string  the second group, not its own
-- --why    string  why it belongs there as well, in a few words
DELETE FROM also_in
WHERE
  thing = $thing
  AND "group" = $group;

INSERT INTO
  also_in (thing, "group", why)
VALUES
  ($thing, $group, $why);
