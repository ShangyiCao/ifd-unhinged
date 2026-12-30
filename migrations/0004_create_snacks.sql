-- The snack wish list. Nothing records who added a snack.
-- COLLATE NOCASE: "Mate" and "mate" count as the same snack.
CREATE TABLE snacks (
    id   INTEGER PRIMARY KEY,
    name TEXT    NOT NULL UNIQUE COLLATE NOCASE
);