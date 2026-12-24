-- What was said of each place when it was last read: in progress, waiting on the author by kind and on something else,
-- ready next, and the latest commit. says is empty where its words may not be shown on a public page.
SELECT
  thing,
  what,
  count,
  says,
  day
FROM
  now_facts
ORDER BY
  thing,
  what;
