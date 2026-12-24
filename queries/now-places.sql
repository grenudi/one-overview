-- Where each place stood when it was last read (overview now): the moment and what was read, whether anything is known
-- of its work, and how many commits landed in its home in the last day and week. tad q now-facts says the rest.
SELECT
  thing,
  read_at,
  read_from,
  whole_home,
  unknown,
  landed_day,
  landed_week
FROM
  now_places
ORDER BY
  thing;
