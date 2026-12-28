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
- Don't log IP addresses or exact times for posting requests. Store rounded
  timestamps for anonymous posts. Use no analytics or trackers.
- Point out every place where identifying information could leak.
- Be honest in the wording shown to users: no promises that no website can keep.
  The plan is to open-source the code so the group can check it.
- The browser's form checks are only for convenience. The backend must check
  everything again.

## Frontend

- Plain HTML, CSS and JS. Pages: index, forum, post, new_post, rules, account
  (hub page with links to log in and sign up), login, signup.
- The nav is the same on every page: Home, Forum, Account, Rules.
  `aria-current="page"` marks the current page; `"true"` marks a sub-page
  (post and new_post → Forum; login and signup → Account).
- The footer holds the "Switch theme" button (`#theme-toggle`), styled as a link.
  `theme.js` stores the theme in localStorage.
- `style.css` is **one file** on purpose, divided into numbered sections with a
  table of contents at the top. Keep it that way.
- Fonts: Press Start 2P (headings and UI), Share Tech Mono (reading text,
  `.reading`), loaded with `@import` at the top of style.css.
- Colors: the palette is defined in `:root` (Endesga 32 plus extras). The rest of
  the file uses only the **role** variables: `--background`, `--panel-background`,
  `--border`, `--text`, `--hint`, `--meta`, `--title`, `--highlight`.
  The peach theme lives in `:root[data-theme="peach"]`.
- Text contrast must be at least 4.5:1 (WCAG), in both themes.
- Class names describe structure, not content: `value-list`, `entry-list`,
  `reading`, `plain-link`, `meta`, `hint`.
- Use semantic HTML, and pick heading levels by structure, not by size.
- The `section.fancy` block on the home page is on hold. The plan is an RPG-style
  top-down tile scene of the group's two offices (different floors of the same
  building, joined by stairs). It waits for a photo of the second office.

## Backend (Rust)

Tools: **Axum** (web framework) on **Tokio**, **Askama** templates (shared
header, nav and footer), **SQLite** via **sqlx**, **argon2** for password hashing.
`cargo run` serves the site on http://localhost:3000.

Roadmap:
1. Setup: "Hello" from Axum ← in progress
2. Serve the real pages, CSS and JS through Axum
3. One shared base template for the header, nav and footer
4. Database: users, posts, replies, invite codes
5. Sign up and log in (hashed passwords, sessions)
6. Real posting and replies, anonymous by default with no account link
7. Privacy: no request logging for posting, rounded timestamps
8. Go online: a VPS with HTTPS
