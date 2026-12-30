# IFD Unhinged

A private website for a group of friends and colleagues: current and former IFD
members, at most about 50 users. The main feature is a forum. The look is pixel art
and retro games.

## How we work

- The owner is a beginner learning web development **step by step**.
- Default: Claude explains a concept and gives the code; the owner types it, then
  asks Claude to check it. Explain *why*, not just *what*, and keep each step small.
- Make edits directly only when the owner asks for it ("can you fix it for me").
- Don't commit unless asked. Suggest committing after a step is finished.

## Privacy rules (most important)

- Posting needs an account. Sign-up needs an invite code.
- **Anonymous posting is the default.** A post shows a name only if the
  "Show my name" checkbox (`show_name`) is ticked.
- Anonymous posts and replies must **not** be linked to an account in the database.
  Admins can delete posts, but they can never see who wrote them.
- Don't log IP addresses or exact times for posting requests. Use no analytics,
  trackers or third-party requests (fonts are self-hosted for this reason).
- All post and reply times are stored rounded down to the full hour. Post lists are
  sorted by newest post (the owner decided against sorting by newest reply).
- Sessions store only a hashed token, the user ID, an expiry **date** and whether
  admin mode is on: no IP, no browser info, no "last active" time.
- Deleted posts must not be recoverable: the database runs with
  `secure_delete` ON (set in `main.rs`).
- Invite codes: shown once when created, then only counted. Nothing records who
  created or used a code. Membership is checked by the admins handing out codes
  personally, not by the website.
- Privacy is explained in two places, one section per feature (Account, Forum,
  Snack Wish List, Home Office, ...): the Rules page (`rules.html`) in everyday
  language for members, and `README.md` with how the code does it and where to
  check. Keep **both** in sync with the code.
- Point out every place where identifying information could leak.
- Be honest in the wording shown to users: no promises that no website can keep.
  The plan is to open-source the code so the group can check it.
- The browser's form checks are only for convenience. The backend must check
  everything again.

## Frontend

- Askama templates in `templates/`, CSS, JS and fonts in `static/` (served at
  `/static/`). Pages: index (`/`), forum, post (`/post/{id}`), new_post, rules,
  account (shows who's logged in, or links to log in and sign up), login, signup.
- `base.html` holds the head, header, nav, `<main>` and footer. Pages fill the
  `title` and `content` blocks. `main` is one column by default; the home page
  adds `class="columns"` through the `main_class` block.
- The nav is the same on every page: Home, Forum, Account, Rules.
  `aria-current="page"` marks the current page; `"true"` marks a sub-page
  (post and new_post → Forum; login and signup → Account).
- The footer holds the "Switch theme" button (`#theme-toggle`), styled as a link.
  `theme.js` stores the theme in localStorage.
- `style.css` is **one file** on purpose, divided into numbered sections with a
  table of contents at the top. Keep it that way.
- Fonts: Press Start 2P (headings and UI), Share Tech Mono (reading text,
  `.reading`). Self-hosted in `static/fonts/` with their OFL licenses, loaded
  with `@font-face`. Never load anything from Google or other third parties.
- Colors: the palette is defined in `:root` (Endesga 32 plus extras). The rest of
  the file uses only the **role** variables: `--background`, `--panel-background`,
  `--border`, `--text`, `--secondary`, `--title`, `--highlight`.
  The peach theme lives in `:root[data-theme="peach"]`.
- Text contrast must be at least 4.5:1 (WCAG), in both themes.
- Class names describe structure, not content: `value-list`, `entry-list`,
  `reading`, `keep-lines` (user-written text with line breaks), `plain-link`,
  `meta`, `columns`. Form messages share one rule: `hint`, `error`, `notice`.
- Use semantic HTML, and pick heading levels by structure, not by size.
- The middle of the home page shows the **liquid cat** ("Is a cat a liquid?",
  after the 2017 Ig Nobel Prize): `static/liquid-cat.js` draws on a 96 × 16
  `<canvas class="pixel-art">`, scaled up with `image-rendering: pixelated`. The
  cat sits, melts into a puddle, flows somewhere else and reforms. The head stays
  whole and sinks in up to just below the nose (`n`), so the puddle still shows
  ears, eyes and nose; only the body is squashed, drawn screen-to-sprite so there
  are no holes. Colors come from the role variables (fur `--text`, face
  `--panel-background`), so it follows the theme. No server code, no data.
  "Reduce motion" shows a sitting cat. The owner tunes the sprite and numbers
  themselves; keep their formatting (single quotes, 2-space indent).
- Ideas dropped for that spot, so they aren't suggested again: a tile scene of
  the two offices (former members never worked there), a shared pixel canvas,
  and "Did you know?" facts.

## Backend (Rust)

Tools: **Axum** (web framework) on **Tokio**, **Askama** templates, **SQLite** via
**sqlx**, **argon2** for password hashing, **axum-extra** cookies, **rand** and
**sha2** for session tokens.
`cargo run` serves the site on http://localhost:3000. After changing `.rs` files
or templates, the server must be restarted; `static/` and database changes don't
need a restart. If the owner reports something not working, check first whether
the running server is older than the code.

Code layout in `src/`:
- `main.rs`: database setup, migrations, router
- `home.rs`: home page (posts, snack list, leaderboard); `rules.rs`: Rules page
- `snacks.rs`: snack wish list; `home_office.rs`: home office leaderboard
- `forum.rs`: post lists (`post_summaries`, shared with the home page), post page,
  new posts, replies
- `account.rs`: account page (`render_account`, also used after creating an invite
  code), change password, delete account
- `login.rs`: log in, log out; `signup.rs`: sign up and the username rule
- `password.rs`: the password rule, Argon2 hashing and checking (`valid`, `hash`,
  `matches`), shared by the three files above
- `admin.rs`: admin mode switch, deleting posts and replies, creating and deleting
  invite codes. Every handler checks admin rights itself; hiding buttons is not enough.
- `session.rs`: sessions and the login cookie (24 h, HttpOnly, SameSite=Lax);
  `current_user`, `current_admin` (admin **in admin mode**), `User::acting_as_admin`
- `error.rs`: `AppError`. Unexpected failures become a 500 page; the details are
  printed to the terminal, never with user input in them. No `unwrap` in handlers.

Database: migrations in `migrations/`. Never edit a migration that has already run;
add a new numbered file instead. `ifd.db` is git-ignored. `seed.sql` holds test data
for a fresh database only.

Roadmap:
1. Setup: "Hello" from Axum ✓
2. Serve the real pages, CSS and JS through Axum ✓
3. One shared base template for the header, nav and footer ✓
4. Database: users, posts, replies, invite codes ✓
5. Sign up, log in, log out (hashed passwords, sessions) ✓
6. Real posting and replies, anonymous by default with no account link ✓
   (rounded timestamps were done here too)
7. Privacy: make sure nothing logs who sends a post: our own terminal output,
   and later the web server and hosting ← next
8. Go online: a VPS with HTTPS. Then add `.secure(true)` to the session cookie,
   and set the server's time zone (times use SQLite's `localtime`).

Admin tools (done): admins switch on admin mode on the account page; then they
can delete posts and replies (with a confirm dialog) and manage invite codes on
the account page. Making someone an admin is done with `sqlite3` on purpose.
`README.md` has a "For admins" section.

Ideas for later: after logging in, return to the page that needed it
(`/login?next=...`, only accepting paths on this site); a styled 404 page;
WOFF2 fonts; friendlier times ("2h ago"); login rate limiting without storing
IP addresses; invite code expiry; letting all members create invite codes.
