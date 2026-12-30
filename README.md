# IFD Unhinged

A private forum for current and former IFD members.

The **Rules** page explains the privacy rules in everyday language. This file
says how the code keeps them and where to check. All tables are in `migrations/`,
each with a comment.

## How privacy works, feature by feature

### Account

- `users` stores the username, an **Argon2 hash** of the password and an admin
  flag (`password.rs`).
- Usernames are unique **ignoring case** (`COLLATE NOCASE` index) and allow only
  single spaces between words (`signup.rs`).
- Signing up **deletes** the invite code in the same transaction that creates the
  account (`signup_submit`).
- Logging in creates a random 32-byte token. The browser keeps it in the
  `session` cookie; the `sessions` table stores its **SHA-256 hash**, the user
  ID, the expiry **date** and admin mode (`session.rs`).
- `session` is the site's only cookie: 24 hours, `HttpOnly`, `SameSite=Lax`, and
  `Secure` when the server runs with `IFD_SECURE_COOKIE=true`.
- Wrong passwords: 5 per username, or 50 in total, within 15 minutes, then logins
  wait. Counted **in memory only**, per username (`login.rs`, bottom).
- Logging out deletes the session. Expired sessions are deleted at the next login.
- **Changing the password** needs the current one and ends all other sessions
  (`session::end_other_sessions`).
- **Deleting the account** needs the password: `DELETE FROM users` removes the
  sessions (`ON DELETE CASCADE`) and makes named posts and replies anonymous
  (`ON DELETE SET NULL`).

### Forum

- `author_id` is set only when "Show my name" is ticked, otherwise `NULL`
  (`forum.rs`).
- Post and reply times are **rounded down to the hour**
  (`strftime('%Y-%m-%d %H:00', 'now', 'localtime')`).
- Post lists are sorted by newest post.
- Deleting a post deletes its replies (`ON DELETE CASCADE`).
- The database runs with **`secure_delete`** ON (`main.rs`): deleted data is
  overwritten in the file.

### Snack Wish List

- `snacks` stores an ID and a name (`snacks.rs`).
- At most **10**, checked and added in one statement
  (`INSERT … SELECT … WHERE count < 10`).
- Names are unique ignoring case. "Bought" deletes the snack.

### Home Office leaderboard

- `home_office` stores a typed-in name, a number of days and the month, like
  `2026-12` (`home_office.rs`).
- Entries from earlier months are **deleted** when the home page loads
  (`leaderboard`).
- Any member can add a name and use +1 and -1. The count is capped at 31; at 0 the
  entry is deleted.

### Admin tools

- Admins switch on **admin mode** first; it's stored in the session.
- Every handler in `admin.rs` checks `session::current_admin` itself.
- Admins can delete posts and replies.
- A new invite code is shown **once**, in the page itself, then only counted.

### Across the whole site

- The program prints only its start message and, in `error.rs`, technical errors
  without user input.
- Fonts are served from `static/fonts/`.
- The theme is stored in the browser's localStorage (`static/theme.js`).
- Askama **escapes** everything people type.

### What this can't protect against

- Whoever runs the server can change the code.
- The hosting company and networks in between see who visits the site.
- In a small group, writing style can give people away.
- Post numbers show the order of posts.
- Backups keep deleted data until they're deleted themselves.
- Anyone can lock a username (or all logins) for 15 minutes with wrong passwords.
- A password typed into the username field stays in the login counter's memory
  for up to 15 minutes.
- The home office leaderboard names people; the Rules page asks members to add
  only people who agree.

## For admins

### Admin mode

**Enter admin mode** on the account page shows the admin tools: deleting posts
and replies, and invite codes. **Leave admin mode** switches back.

Making someone an admin is done by hand:

```bash
sqlite3 ifd.db "UPDATE users SET is_admin = 1 WHERE username = 'their-name';"
```

### Invite codes

- Create codes on the account page, in admin mode, and copy them right away.
- Send each code privately to **one** person you know is a current or former IFD
  member.
- Each code works once.
- **Delete all unused codes** if one may have reached the wrong person.

## Trying it on your own computer

The site then runs only on your computer (`127.0.0.1`), with its data in `ifd.db`
in the project folder.

### 1. Install the tools

- **Rust**: <https://rustup.rs> (on Windows, accept the Visual Studio build tools).
- **A C compiler**: `sudo apt install build-essential` (Debian/Ubuntu),
  `xcode-select --install` (macOS), the build tools above (Windows).
- **`sqlite3`**: `sudo apt install sqlite3` (Debian/Ubuntu), preinstalled
  (macOS), `winget install SQLite.SQLite` (Windows).
- **Git**: <https://git-scm.com>

### 2. Download and start it

```bash
git clone https://github.com/ShangyiCao/ifd-unhinged.git
cd ifd-unhinged
cargo run
```

The first build takes a few minutes. Then open http://localhost:3000.
**Ctrl+C** stops the site.

### 3. Make the first account

In a second terminal, in the same folder:

```bash
sqlite3 ifd.db "INSERT INTO invite_codes (code) VALUES ('my-first-code');"
```

Sign up with `my-first-code`. To try the admin tools, make the account an admin
(the name exactly as typed at sign-up):

```bash
sqlite3 ifd.db "UPDATE users SET is_admin = 1 WHERE username = 'your-name';"
```

### Good to know

- **Start over**: stop the site, delete `ifd.db`, start it again.
- **New version**: stop the site, `git pull`, `cargo run`.
- **Other port or database**:
  `IFD_ADDRESS=127.0.0.1:3001 IFD_DATABASE=test.db cargo run`
  (PowerShell: `$env:IFD_ADDRESS="127.0.0.1:3001"` first).
- **Feedback**: a GitHub issue, or tell Shangyi.
