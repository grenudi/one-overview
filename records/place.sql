-- Place a thing we make on the overview: its group, its sort and its home (a thing of that id is replaced). Its one line is
-- read from the home - the GitHub description, or the description in the Cargo.toml at --path - by `overview gather`.
-- --id        string          its name, as people call it
-- --group     string          the group it belongs to (tad sql "from groups" lists them)
-- --sort      string          tool, library, bundle, packages, fork, phone-lab, base, shelf, rules, idea or study
-- --repo      string          its repository, OWNER/NAME
-- --path      string?         where in the repository it is, when it is one part of it
-- --standing  string = active  active, paused, idea or retiring
-- --line      string?         only where the home says no line of its own for it
DELETE FROM things_made
WHERE
  id = $id;

DELETE FROM resting
WHERE
  repo = $repo;

INSERT INTO
  things_made (id, "group", sort, repo, path, standing, line)
VALUES
  (
    $id,
    $group,
    $sort,
    $repo,
    $path,
    $standing,
    $line
  );
