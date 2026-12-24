CREATE TABLE raw AS SELECT * FROM read_csv('changes.tsv', delim='\t', header=false, quote='', escape='', columns={'commit':'VARCHAR','day':'DATE','file':'VARCHAR','subject':'VARCHAR'});
-- kept: no release, no dependency move (chore of either sort), and none of the files a release or a lock writes
CREATE TABLE kept AS SELECT *, split_part(file,'/',1) AS folder FROM raw
 WHERE NOT regexp_matches(subject,'^chore(\([^)]*\))?!?: ?(release|.*release v)') AND NOT regexp_matches(subject,'^chore\(deps\)')
   AND file NOT LIKE '%Cargo.lock' AND file NOT LIKE '%CHANGELOG.md';
CREATE TABLE crate(folder VARCHAR, thing VARCHAR);
INSERT INTO crate VALUES ('osfact','osfact'),('lpoco','lpoco'),('devlab','lpoco-lab'),('bringup','lpoco-bringup'),('attended','lpoco-attended'),('host','lpoco-host'),('health','lpoco-health'),('layer','lpoco-layer'),('tone','lpoco-tone'),('ffs-acm','lpoco-ffs-acm'),('manifest','lpoco-manifest'),('image-install','image-install'),('image-set','image-set'),('lease-petter','lpoco-lease-petter'),('root-finder','lpoco-root-finder'),('text-tidy','text-tidy');
CREATE TABLE ch AS SELECT DISTINCT commit, day, thing, subject FROM kept JOIN crate USING(folder);
