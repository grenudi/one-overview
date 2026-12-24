# git log COMMIT --no-merges --no-renames --name-only --format='@%H%x09%as%x09%s', as rows: commit, day, file, subject
BEGIN { FS = OFS = "\t" }
/^@/ { commit = substr($1, 2); day = $2; subject = $3; for (i = 4; i <= NF; i++) subject = subject " " $i; next }
NF { print commit, day, $0, subject }
