# IFD Unhinged

A private forum for current and former IFD members.

The **Rules** page on the site explains the privacy rules in everyday language.
This file explains **how** the code keeps them, and where to look to check it
yourself. If the code and this file ever disagree, the code is what actually runs,
so please report the difference.

All tables are created by the SQL files in `migrations/`; each table has a comment
saying what it's for.

## How privacy works, feature by feature

### Account

- The `users` table stores the username, an **Argon2 hash** of the password
  (never the password itself) and an admin flag. No email, real name or sign-up
  date.
- Usernames are unique **ignoring upper and lower case** (a `COLLATE NOCASE`
  index), and may only have single spaces between words. Both rules stop someone
  from signing up as a lookalike of another member ("anna" next to "Anna", or
  "Anna  Meier" with two spaces, which looks the same on a page).
- Signing up needs an invite code. In `signup.rs` (`signup_submit`), the code is
  **deleted** in the same transaction that creates the account, so nothing records
  who used which code.
- Logging in creates a **session**: a random 32-byte token. The browser gets the
  token in a cookie; the `sessions` table stores only its **SHA-256 hash**, the user
  ID, the **date** it expires and whether admin mode is on. No IP address, browser
  or "last active" time. See `session.rs`.
- The cookie, `session`, is the only one the site sets. It lasts 24 hours, is
  `HttpOnly` (scripts on the page can't read it) and `SameSite=Lax` (other websites
  can't use it to post in your name).
- **Wrong passwords are limited** (`login.rs`, bottom): after 5 wrong passwords
  for one username within 15 minutes, that username can't log in for the rest of
  the 15 minutes, and after 50 wrong passwords in total, nobody can. This is
  counted **only in the server's memory**: a username and the moments of its
  failed logins, no IP address, nothing written to disk, all forgotten after 15
  minutes or a restart. The catch: anyone can lock out a member (or everyone) for
  15 minutes on purpose. And if you type your password into the username field by
  mistake, it sits in that memory list for up to 15 minutes.
- The cookie gets the `Secure` flag (sent over HTTPS only) when the server runs
  with `IFD_SECURE_COOKIE=true`, which the online server must do.
- Logging out deletes the session row. Expired sessions are deleted the next time
  anyone logs in.
- **Changing the password** (account page) needs the current password. It also
  deletes all your other sessions (`session::end_other_sessions`), so anyone else
  who knew the old password is logged out.
- **Deleting the account** (account page) needs the password too. It's a single
  `DELETE FROM users`; the database does the rest: your sessions are deleted
  (`ON DELETE CASCADE`), and posts and replies where you showed your name stay but
  become anonymous (`ON DELETE SET NULL`). They aren't deleted, because that would
  also delete other people's replies. Thanks to `secure_delete`, your username and
  password hash are overwritten in the database file (backups made before still
  contain them).

### Forum

- Posts and replies are **anonymous by default**. In `forum.rs`, `author_id` is set
  only when "Show my name" is ticked; otherwise it is `NULL`. There is no hidden
  column, so not even admins can look up who wrote an anonymous post.
- Posting checks the login cookie to make sure you're a member. That check is only
  used to allow the post and is not written anywhere.
- All post and reply times are stored **rounded down to the full hour**
  (`strftime('%Y-%m-%d %H:00', 'now', 'localtime')`), so they can't be matched
  exactly with when someone was online.
- Post lists are sorted by **newest post**, not by newest reply. With hour
  precision, sorting by reply time would often be ambiguous.
- Post numbers count up (1, 2, 3…), so the **order** of posts and replies is
  visible. This narrows down *when* something was posted, but not *who* posted it.
- Deleting a post also deletes its replies (`ON DELETE CASCADE`). The database runs
  with `secure_delete` ON (set in `main.rs`), so deleted text is **overwritten** in
  the file and can't be recovered from it. Backups made before a deletion still
  contain it.

### Snack Wish List

- The `snacks` table has only an ID and a name: **no author column**, so nothing
  records who added a snack or marked it as bought. See `snacks.rs`.
- At most **10** snacks. The limit is checked and the snack added in **one** SQL
  statement (`INSERT … SELECT … WHERE count < 10`), so two people can't both add
  the 10th snack at the same time.
- Names are unique, ignoring upper and lower case (`COLLATE NOCASE`).
- "Bought" deletes the snack. This is also how unwanted entries are removed.
- There is no voting on purpose: allowing one vote per person would mean storing
  who voted for what.

### Home Office leaderboard

- The `home_office` table stores a name, a number of days and the month, like
  `2026-12`. Names are typed in by hand and **not linked to accounts**, and there is
  no author column. See `home_office.rs`.
- Monthly reset: when the home page loads, entries from earlier months are
  **deleted**, not archived (`leaderboard` in `home_office.rs`).
- Any member can add a name and use +1 and -1 on any entry. At zero days the entry
  is deleted. The count is capped at 31.
- Unlike the rest of the site, this list **is about named people** and their work
  habits. The site can't check whether someone agreed to be on it; the Rules page
  asks members to only add people who are happy to be there.

### Admin tools

- Admins have to switch on **admin mode** first. It's stored in their session, so
  it's off again after logging out.
- Every admin handler in `admin.rs` checks `session::current_admin` itself. Hiding
  the buttons isn't the protection; the check on the server is.
- Admins can delete posts and replies, but they see exactly what everyone else
  sees: anonymous posts have no author to show.
- Invite codes are shown **once**, right after they're created, and never put in a
  URL (so they don't end up in the browser history). After that the page only shows
  how many are unused. Nothing records who created a code.

### Across the whole site

- **No request logs**: no record of who opened which page or who sent which post.
  When something breaks, `error.rs` prints the technical error in the server's
  terminal. Those messages never contain what someone typed.
- **No third-party requests**: the fonts are served from this site (`static/fonts/`),
  and there are no analytics or trackers.
- The **theme** choice (dark or peach) is stored in the browser's localStorage by
  `static/theme.js` and never sent to the server.
- Everything people type is **escaped** before it's shown (Askama does this), so
  nobody can put their own HTML or scripts on a page.

### What this can't protect against

- **Whoever runs the server can change the code.** An admin could add logging back,
  and you couldn't see that from the outside. Anonymity here relies on trust in the
  admins, and on this code being open so you can check it.
- **Systems in between**, like the hosting company or your workplace network, can
  see that you visit the site (but not what you post, thanks to HTTPS).
- **Writing style.** In a group this small, people may recognize you by what you
  write or how you write it.

## For admins

### Admin mode

Click **Enter admin mode** on the account page to see the admin tools, and
**Leave admin mode** to switch back. In admin mode you can delete posts and
replies, and manage invite codes.

To make someone an admin (on purpose, there is no button for this):

```bash
sqlite3 ifd.db "UPDATE users SET is_admin = 1 WHERE username = 'their-name';"
```

### Invite codes

- Create codes on the account page, in admin mode. Copy a new code right away: it
  won't be shown again.
- Send each code to **one** person you know is a current or former IFD member,
  privately (in person or a direct message, never in a group chat).
- Each code works once.
- **Delete all unused codes** if one may have reached the wrong person, then
  create new ones for whoever still needs them.

## Trying it on your own computer

You can run the whole site on your own computer to try it out. It's only
reachable from that computer (`127.0.0.1`), so nobody else can see it, and your
test accounts and posts stay in a file on your disk.

### 1. Install the tools

- **Rust**: follow <https://rustup.rs>. On Windows, the installer also offers the
  Visual Studio build tools: say yes, they're needed.
- **A C compiler** (the database library is compiled along with the site):
  - Debian/Ubuntu: `sudo apt install build-essential`
  - macOS: `xcode-select --install`
  - Windows: comes with the build tools above
- **The `sqlite3` command-line tool**, to create the first invite code:
  - Debian/Ubuntu: `sudo apt install sqlite3`
  - macOS: already installed
  - Windows: `winget install SQLite.SQLite`, then open a new terminal
- **Git**, to download the code: <https://git-scm.com>

### 2. Download and start it

```bash
git clone https://github.com/ShangyiCao/ifd-unhinged.git
cd ifd-unhinged
cargo run
```

The first start builds everything, which takes a few minutes. When it says
`Listening on http://127.0.0.1:3000`, open http://localhost:3000 in your browser.
The database `ifd.db` is created in the folder on the first run. Leave the
terminal open; **Ctrl+C** stops the site.

### 3. Make yourself the first account

Nobody can sign up without an invite code, so make the first one by hand. In a
**second** terminal, in the same folder:

```bash
sqlite3 ifd.db "INSERT INTO invite_codes (code) VALUES ('my-first-code');"
```

Sign up on the site with `my-first-code`. To try the admin tools too, make your
account an admin (the name exactly as you typed it at sign-up):

```bash
sqlite3 ifd.db "UPDATE users SET is_admin = 1 WHERE username = 'your-name';"
```

Then click **Enter admin mode** on the account page. From there you can create
more invite codes, to try sign-up again or to make a second account.

### Good to know

- **Starting over**: stop the site, delete `ifd.db`, start it again.
- **Getting a new version**: stop the site, run `git pull`, then `cargo run`.
- **Another port or database file**, if port 3000 is taken:
  `IFD_ADDRESS=127.0.0.1:3001 IFD_DATABASE=test.db cargo run`
  (on Windows PowerShell, set them first with `$env:IFD_ADDRESS="127.0.0.1:3001"`).
- **Feedback**: open an issue on GitHub, or tell Shangyi directly.
