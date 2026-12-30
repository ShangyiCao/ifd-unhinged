# IFD Unhinged

A private forum for current and former IFD members.

The code is open so that anyone in the group can check how anonymity works.
This file explains it in plain words. If the code and this file ever disagree,
the code is what actually runs, so please report the difference.

## Anonymity and privacy

### What the site stores about you

| What | Stored | Why |
|---|---|---|
| Username | yes | to log in, and to show on posts where you tick "Show my name" |
| Password | **no**, only an Argon2 hash of it | to check your password without knowing it |
| Email, real name | **no** | not needed |
| Which invite code you used | **no**, the code is deleted when used | so nobody can tell who invited whom |
| Admin flag | yes | so admins can delete posts |
| Login sessions | a hash of the session token, your user ID, the **date** it expires, whether admin mode is on | to keep you logged in |
| Who added or bought a snack | **no**, the list stores only snack names | not needed |
| IP address, browser, "last active" time | **no** | they could link you to anonymous posts |

### Anonymous posts

- Posts and replies are **anonymous by default**. Your name is shown only if you
  tick "Show my name".
- An anonymous post is stored with **no link to your account**: its `author_id`
  is empty (NULL). There is no hidden column, so admins can't look it up either.
  Admins can delete posts, but they can't see who wrote an anonymous one.
- When you post, the server checks your login cookie to make sure you're a member.
  It uses this only for the check and doesn't write down who you are.
- The times of all posts and replies are stored **rounded down to the full hour**
  (a post written at 21:06 shows 21:00), so they can't be matched exactly with
  when someone was online.
- Post lists are sorted by **newest post**, not by newest reply. Times only have
  hour precision, so sorting by reply time would often be ambiguous.
- Post numbers count up (1, 2, 3…), so the **order** of posts and replies is
  visible. This narrows down *when* something was posted, but not *who* posted it.
- When an admin deletes a post or reply, its text is **overwritten** in the
  database file (SQLite's `secure_delete`), so it can't be recovered from the file.
  Backups made before the deletion still contain it.

### Snack wish list

- Any member can add a snack, up to **10** on the list. "Mate" and "mate" count
  as the same snack.
- Any member can mark a snack as **bought**, which removes it and frees a slot.
  This is also how unwanted entries are removed.
- The list stores only the snack names, with no link to who added or removed them.
  There is no voting on purpose: one vote per person would mean storing who voted.

### Logs

- The server doesn't keep request logs: no record of who opened which page or
  who sent which post.
- When something breaks, the server prints the technical error message in its own
  terminal. These messages never contain what you typed.

### Cookies and browser storage

- **One cookie**, `session`, set only when you log in. It holds a long random
  token that proves you're logged in. It lasts 24 hours or until you log out.
  It's `HttpOnly` (scripts on the page can't read it) and `SameSite=Lax`
  (other websites can't use it to post in your name). No tracking or analytics
  cookies.
- Your **theme choice** (dark or peach) is stored in your browser's localStorage.
  It never leaves your browser.
- **Fonts** are served from this site, not from Google Fonts, so loading a page
  doesn't contact any other server.

### What this can't protect against

- **Whoever runs the server can change the code.** An admin could add logging back,
  and you couldn't see that from the outside. Anonymity here relies on trust in the
  admins, and on this code being open so you can check it.
- **Systems in between**, like the hosting company or your workplace network, can
  see that you visit the site (but not what you post, thanks to HTTPS).
- **Your writing style.** In a group this small, people may recognize you by what
  you write or how you write it.

## For admins

### Admin mode

Admins see the admin tools only after clicking **Enter admin mode** on the
account page (and **Leave admin mode** to switch back). Admin mode belongs to one
login and is off again after logging out. In admin mode you can delete posts and
replies, and manage invite codes.

To make someone an admin (on purpose, there is no button for this):

```bash
sqlite3 ifd.db "UPDATE users SET is_admin = 1 WHERE username = 'their-name';"
```

### Invite codes

- Create codes on the account page, in admin mode. A new code is shown **once**:
  copy it right away. After that, the page only shows how many codes are unused.
- Send each code to **one** person you know is a current or former IFD member,
  privately (in person or a direct message, never in a group chat).
- Each code works once. It is deleted when someone signs up with it, and nothing
  records who used which code, or who created it.
- **Delete all unused codes** if one may have reached the wrong person, then
  create new ones for whoever still needs them.

## Running it locally

Needs Rust and the `sqlite3` command-line tool.

```bash
cargo run
```

Then open http://localhost:3000. The database `ifd.db` is created on the first run.
For the very first account, create an invite code by hand, then make that
account an admin (see above):

```bash
sqlite3 ifd.db "INSERT INTO invite_codes VALUES ('some-code');"
```
