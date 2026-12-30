-- The whole database. Privacy rules are explained in README.md.

-- Accounts. Only a username and a password hash, no email or real name.
CREATE TABLE users (
    id            INTEGER PRIMARY KEY,
    username      TEXT    NOT NULL UNIQUE,
    password_hash TEXT    NOT NULL,
    is_admin      INTEGER NOT NULL DEFAULT 0
);

-- Usernames must be unique ignoring upper and lower case, so nobody can
-- sign up as "anna" when "Anna" exists and pretend to be her on named posts.
CREATE UNIQUE INDEX users_username_nocase ON users (username COLLATE NOCASE);

-- Unused invite codes. A code is deleted when someone signs up with it.
CREATE TABLE invite_codes (
    code TEXT PRIMARY KEY
);

-- Login sessions: only a hash of the token, never the token itself.
-- admin_mode: admins see the admin tools only after switching it on.
-- Deleting a user deletes their sessions too.
CREATE TABLE sessions (
    token_hash TEXT    PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_on TEXT    NOT NULL,  -- a date, e.g. '2026-12-31'
    admin_mode INTEGER NOT NULL DEFAULT 0
);

-- Forum posts and replies. author_id is NULL for anonymous posts,
-- and becomes NULL if the author's account is deleted.
-- created_at is rounded down to the full hour, e.g. '2026-12-30 21:00'.
CREATE TABLE posts (
    id         INTEGER PRIMARY KEY,
    title      TEXT    NOT NULL,
    body       TEXT    NOT NULL,
    author_id  INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at TEXT    NOT NULL
);

-- Deleting a post deletes its replies too.
CREATE TABLE replies (
    id         INTEGER PRIMARY KEY,
    post_id    INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    body       TEXT    NOT NULL,
    author_id  INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at TEXT    NOT NULL
);

-- The snack wish list. Nothing records who added a snack.
-- COLLATE NOCASE: "Mate" and "mate" count as the same snack.
CREATE TABLE snacks (
    id   INTEGER PRIMARY KEY,
    name TEXT    NOT NULL UNIQUE COLLATE NOCASE
);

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
