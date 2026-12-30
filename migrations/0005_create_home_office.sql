-- The home office leaderboard: names and days, for one month at a time.
-- Names are typed in by members and are not linked to accounts.
-- Nothing records who added a name or changed a number.
CREATE TABLE home_office (
    id    INTEGER PRIMARY KEY,
    name  TEXT    NOT NULL COLLATE NOCASE,
    days  INTEGER NOT NULL,
    month TEXT    NOT NULL,  -- e.g. '2026-12'
    UNIQUE (name, month)
);
