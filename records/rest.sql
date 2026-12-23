-- Say that a public repository is not worked on: it is listed as resting, not drawn (a repository of that name is replaced).
-- --repo  string  the repository, OWNER/NAME
-- --why   string  why it rests, in a few words
DELETE FROM resting
WHERE
  repo = $repo;

INSERT INTO
  resting (repo, why)
VALUES
  ($repo, $why);
