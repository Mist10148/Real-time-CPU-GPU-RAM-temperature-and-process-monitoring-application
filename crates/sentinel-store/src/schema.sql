CREATE TABLE preferences (
  id INTEGER PRIMARY KEY CHECK(id = 1),
  recording INTEGER NOT NULL CHECK(recording IN (0,1)),
  names INTEGER NOT NULL CHECK(names BETWEEN 0 AND recording),
  budget INTEGER NOT NULL CHECK(budget IN (128,256,512)),
  committed INTEGER
) STRICT;
INSERT INTO preferences VALUES(1,0,0,512,NULL);
CREATE TABLE buckets (
  start INTEGER PRIMARY KEY,
  finish INTEGER NOT NULL CHECK(finish > start),
  width INTEGER NOT NULL CHECK(width IN (0,10000,60000)),
  payload TEXT NOT NULL CHECK(json_valid(payload))
) STRICT;
CREATE INDEX tier ON buckets(width,start);
CREATE TABLE incidents (
  resource TEXT NOT NULL CHECK(resource IN ('CPU','Memory')),
  start INTEGER NOT NULL,
  finish INTEGER NOT NULL CHECK(finish >= start),
  state TEXT NOT NULL CHECK(state IN ('active','recovering','interrupted','resolved')),
  PRIMARY KEY(resource,start)
) STRICT;
PRAGMA user_version=1;
