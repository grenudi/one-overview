CREATE OR REPLACE TABLE ch2 AS WITH k AS (SELECT DISTINCT commit, thing, subject, day FROM kept JOIN crate USING(folder) WHERE file NOT LIKE '%Cargo.toml'),
 small AS (SELECT commit FROM k GROUP BY 1 HAVING count(*) <= 5)
 SELECT * FROM k WHERE commit IN (SELECT commit FROM small);
CREATE OR REPLACE TABLE dep AS SELECT DISTINCT "from" a,"to" b FROM read_json('data/seen_relations.json') WHERE kind<>'released-with'
 UNION SELECT DISTINCT "from","to" FROM read_json('data/relations.json');
CREATE OR REPLACE TABLE fam AS SELECT DISTINCT "from" a,"to" b FROM read_json('data/seen_relations.json') WHERE kind='released-with';
CREATE OR REPLACE TABLE pairs AS WITH n AS (SELECT thing,count(*) n FROM ch2 GROUP BY 1),
 s AS (SELECT x.thing a,y.thing b,count(*) shared FROM ch2 x JOIN ch2 y ON x.commit=y.commit AND x.thing<y.thing GROUP BY 1,2)
 SELECT s.a,s.b,shared,na.n na,nb.n nb, round(100.0*shared/((na.n+nb.n)/2.0)) pct_avg, round(100.0*shared/least(na.n,nb.n)) pct_min,
  EXISTS(SELECT 1 FROM dep d WHERE (d.a=s.a AND d.b=s.b) OR (d.a=s.b AND d.b=s.a)) tied,
  EXISTS(SELECT 1 FROM fam f WHERE (f.a=s.a AND f.b=s.b) OR (f.a=s.b AND f.b=s.a)) fam
 FROM s JOIN n na ON na.thing=s.a JOIN n nb ON nb.thing=s.b;
