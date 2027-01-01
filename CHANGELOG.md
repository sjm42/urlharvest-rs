# Changelog

What changed in each version of `urlharvest`, newest first.

Versions up to 2.2.3 were reconstructed from the git log: from the commit messages and, where those say little, from
the changes themselves. There are no release tags, so a version is dated by the commit that set it in `Cargo.toml`, and
commits made after a version bump are listed under the next version. Each version ends with its original commit messages
and hashes. About 1600 routine `cargo update` commits that only touch `Cargo.lock` are left out.

Jump to: [2.2 robustness](#220---2026-10-19) · [2.0 Axum](#200---2025-10-08) · [1.4 PostgreSQL](#140---2024-03-23) ·
[1.0](#100---2023-05-28) · [0.6 JSON config](#060---2022-05-09) · [0.1 beginnings](#010---2021-08-09)

## Unreleased

## 2.2.9 - 2027-01-01

- Instagram posts and Reels show the page's Open Graph title when available, with the HTML title as a fallback.
  Use the refresh button to update a title that was already fetched.

## 2.2.8 - 2027-01-01

- YouTube watch, Shorts, live, embed and `youtu.be` links now show the video's title on the generated pages and in
  search. Use the refresh button to update a title that was already fetched.

## 2.2.7 - 2027-01-01

- Public X and Twitter post links now show the author and a post excerpt on the generated pages and in search.
  Use the refresh button to update a title that was already fetched.

## 2.2.6 - 2027-01-01

- Updated dependencies, including jiff 1.2.

## 2.2.5 - 2026-12-31

- Replaced the unmaintained date and time libraries chrono and chrono-tz with jiff.
- Fixed times that `--read-history` gives to URLs posted during the hour that is repeated when daylight saving ends. They
  are now taken as the first occurrence, as documented, instead of the second. URLs imported earlier are not changed.
- Timezones follow the system's timezone data, so rule changes come with system updates. Data bundled in the program is
  used for names that the system does not have.
- The error message for an unknown timezone names the right setting, `template_timezone`.
- The program can be built without git, such as from a source archive. The branch and commit are then shown as `unknown`
  in the `--debug` log.
- The commit shown in the `--debug` log is always the one that was built. It could be an older one.
- Debug builds notice new migrations. Earlier they could leave them out until something else changed.

## 2.2.4 - 2026-12-31

- Updated tokio to 1.55 and itertools to 0.16, along with mio, socket2 and getrandom.
- The FreeBSD/OPNsense build no longer needs libc pinned to 0.2.189. Version 0.2.190 had removed a constant that the log
  tailer's dependencies use there. It is back since 0.2.191, which is now the minimum. The pin had also held back tokio
  and the other crates above.
- Added this changelog and the MIT license text, and renamed `LICENSE` to `LICENSE-APACHE`. The license itself is still
  `MIT OR Apache-2.0`.
- Reorganized the README, with a feature list, a table of contents, the URL layout that the web pages expect, and the
  variables available to templates.

## 2.2.3 - 2026-12-04

- Fixed TLS setup by selecting AWS-LC as the crypto provider at startup, for both PostgreSQL and HTTPS connections. It
  supports the hybrid post-quantum key exchange `X25519MLKEM768`.
- Documented the `sslmode` and `sslrootcert` options of `db_url`.

Commits: Fix TLS `375860a`

## 2.2.2 - 2026-12-02

- Page titles are fetched over HTTP/1.1 only, as some sites caused HTTP/2 protocol errors.

Commits: Disable http/2 `51d62e3`

## 2.2.1 - 2026-10-19

- `urllog_generator` no longer regenerates the pages when a URL is only inserted, but when its metadata arrives. It
  listens on the new notification channel `url_pages_changed`. Changes within two seconds are handled in one round.

**Upgrading:** the migration is applied when any updated program starts. Restart `urllog_generator` to switch channels.

Commits: Improve triggers `66b873f`

## 2.2.0 - 2026-10-19

**Security**

- Metadata is fetched only from public HTTP and HTTPS addresses, also after redirects and DNS lookups, so that a URL
  posted on a channel cannot reach your internal network. URLs with embedded credentials are refused.
- HTTPS certificates are now verified. Earlier versions accepted any certificate.
- Response size, redirects and total fetch time are limited, and HTTP proxies set in the environment are ignored.
- URLs are fully HTML-escaped on the generated pages and in search results.

**Changed**

- Search accepts any text, such as `#` in channel names, Unicode and URL punctuation. It used to allow only a limited
  set of ASCII characters.
- A URL seen several times shows its newest title instead of an arbitrary one, and search matches that title.
- `/remove_url` and `/remove_meta` answer 400 to an invalid ID.
- Malformed URLs and those over 2048 bytes are skipped.
- The harvester stops with an error if the database or log reading fails. It used to stop quietly when log reading
  failed. Inserts are no longer retried, as that could store duplicates.
- Each program keeps a small pool of database connections, with timeouts. The search server used to open a new pool for
  every request.

**Fixed**

- `--read-history` uses the dates in the logs again. Since 0.6.9 it had ignored the date lines, so old URLs were stored
  under the date of the import. Single-digit days padded with a space are recognized too.
- History import and `migrate_db` use real transactions on PostgreSQL. `migrate_db` rolls back completely on an error.
- Titles are extracted without building a document tree, so deeply nested pages do no harm.

Tests were added for all of the above.

Commits: Heavy refactoring, improve robustness `6d57e2c`

## 2.1.3 - 2026-10-07

- Fixed the FreeBSD/OPNsense build by pinning libc to 0.2.189.

Commits: oops `ea07013`; Fix FreeBSD build `f191da8`

## 2.1.2 - 2026-08-05

- Added light and dark themes to all pages. They follow the browser's preference unless one is chosen on the page.
- Styles and scripts moved from the templates to shared files in `static/`.
- Added page templates for more channels: `hamfi`, `kädenvääntö` and `saab`.

**Upgrading:** copy `static/` to the HTML directory before installing the new templates.

Commits: Enable light/dark mode `7b12d1b`; tweaks `3c3ce1c`, `5048e45`; oops `fd9beb4`; oops2 `6479492`; #saab
`ae463d3`

## 2.1.1 - 2026-07-20

- Removed the database table `url_changed`, which nothing uses since 2.1.0.

**Upgrading:** any program older than 2.1.0 fails without the table. Update all of them first.

Commits: Migrate db `763d52d`

## 2.1.0 - 2026-07-20

- `urllog_meta` and `urllog_generator` react to database changes at once, through PostgreSQL notifications sent by
  triggers. They used to poll every 2 and 10 seconds.

Commits: Refactoring the trigger mechanism `4ff01ce`

## 2.0.6 - 2026-07-20

- Updated the Tera template engine to version 2. A test now renders all the templates in the repository.

Commits: Tera update `40d4e58`

## 2.0.5 - 2026-06-14

- Dependency updates only.

Commits: pfft `9cee58d`

## 2.0.4 - 2026-06-12

- Updated reqwest to 0.13 and SQLx to 0.9.
- Added `AGENTS.md` and the development checks to the README.

Commits: Docs & deps update `f637898`

## 2.0.3 - 2026-02-15

- Rewrote the README to cover the architecture, configuration and deployment.

Commits: Update readme `d682480`

## 2.0.2 - 2026-01-02

- Internal cleanup and common formatting rules in `rustfmt.toml`.

Commits: Refactoring `e8da940`

## 2.0.1 - 2025-11-20

- Removed a few possible panics from `urllog_generator` and `migrate_db`.

Commits: tweaks `ce5d48e`

## 2.0.0 - 2025-10-08

- The search server uses Axum instead of Warp. Errors now have a proper HTTP status, 400 or 500, instead of 200 with an
  error text.

Commits: cargo update `e012a2c`; Migrate from Warp to Axum `ccad77d`

## 1.8.0 - 2025-08-15

- Adapted the search server to a newer Warp.

Commits: fixed `2bec441`

## 1.7.1 - 2025-05-07

- Updated the build script for a newer `build-data`.

Commits: Tweaks `eb0d065`

## 1.7.0 - 2025-02-21

- Moved to the Rust 2024 edition.

Commits: Version bump, Rust 2024 `99f4dd4`

## 1.6.0 - 2024-08-22

- Each page template can have its own timezone, with the new setting `template_timezone`. All pages used UTC before.

**Upgrading:** the setting is required. Use `{"*": "UTC"}` to keep the old behavior.

Commits: Add timezone support for templates `76b9a1d`

## 1.5.0 - 2024-04-16

- Logging uses `tracing`, which changes the format of the log lines.

Commits: Update README.md `18bd267`; Migrate to tracing `c84ff55`

## 1.4.2 - 2024-03-27

- Fixed search, which had not worked since the move to PostgreSQL. There was no version 1.4.1.

Commits: SQL fix `276f6f1`

## 1.4.0 - 2024-03-23

- **The database is now PostgreSQL** instead of SQLite.
- `migrate_db` copies an existing SQLite database to PostgreSQL. It replaces `db_migrate`.
- Channel pages list every nick that posted a URL instead of just one.

**Upgrading:** the setting `db_file` is replaced by `db_url`. Create a PostgreSQL database and run `migrate_db`.

Commits: Migrate to postgresql `cba09f5`

## 1.3.0 - 2024-03-21

- Pages in other character sets than UTF-8 are decoded correctly, and HTTP/2 is supported when fetching them.

Commits: Update deps `c2542e7`

## 1.2.3 - 2024-03-10

- Dependency updates and small cleanups.

Commits: Deps update, tweaks `f56a746`

## 1.2.2 - 2024-01-02

- Updated Handlebars to version 5.

Commits: Deps & tweaks `4de7690`

## 1.2.1 - 2023-12-04

- Command line options are parsed with clap instead of structopt.

Commits: Migrate to clap `6d6a78d`

## 1.2.0 - 2023-11-25

- Pages are fetched with reqwest. Compressed responses and all text types are supported, not only HTML, and HTTP errors
  are recorded as such.

Commits: Refactoring, use reqwest now `cc4d9db`

## 1.1.6 - 2023-11-14

- Pages with invalid UTF-8 get a title instead of an error.

Commits: UTF8 is lossy now `0905432`

## 1.1.5 - 2023-11-11

- Dependency updates only.

Commits: Deps `7087a69`

## 1.1.4 - 2023-11-04

- OpenSSL is no longer needed. TLS uses rustls everywhere.

Commits: No openssl anymore `597ab36`

## 1.1.3 - 2023-10-31

- Fetching follows up to three redirects and gives up after five seconds.

Commits: Support http redirects & timeout `608b4b8`

## 1.1.2 - 2023-10-31

- Fixed fetching of pages that send a character set in their content type. Requests identify themselves with a
  user agent.

Commits: URL fetch fixes `6f5798b`

## 1.1.1 - 2023-10-31

- Only HTML is processed for titles. Other content types are ignored.

Commits: Refactoring `75ae553`

## 1.1.0 - 2023-10-31

- `urllog_meta` fetches pages with its own HTTP client, based on hyper and rustls, instead of the one in `webpage`.

Commits: Refactoring `852045a`

## 1.0.1 to 1.0.9 - 2023-06-06 to 2023-10-25

- Dependency updates, including SQLx 0.7 (1.0.4) and `webpage` 2 (1.0.9), and small cleanups.

Commits: Deps `b6d655e`, `c9676bd`, `71cf3ec`, `e41b518`, `b8e6e44`, `d05ae35`, `01caf63`; Small cleanups `42405bb`;
cargo update `72b86a7`

## 1.0.0 - 2023-05-28

- The same as 0.6.19 with updated dependencies.

Commits: Deps, bump version `f14fd0d`

## 0.6.19 - 2023-05-07

- The search server handles requests concurrently, and search allows brackets, `;`, `|` and `\`.
- A failed round of page generation is logged and retried instead of stopping `urllog_generator`.

Commits: Better error handling, avoid blocking `cf391c2`

## 0.6.15 to 0.6.18 - 2023-03-11 to 2023-05-04

- Dependency updates only.

Commits: Deps `2b95e7c`, `2445969`, `2916ec3`, `cd73ece`, `f2117ef`

## 0.6.14 - 2023-02-20

- Titles can be 400 bytes long instead of 42.
- Waiting no longer blocks the async runtime.

Commits: Allow longer titles `9e1cd55`; Oops use tokio sleep() everywhere `4466479`

## 0.6.13 - 2023-01-11

- Extra whitespace is removed from titles, and long ones are cut to 42 bytes.

Commits: Update deps, cleanup url title `38d92c4`

## 0.6.11 to 0.6.12 - 2022-12-17 to 2022-12-28

- Dependency updates, including `linemux` 0.3, and internal cleanup.

Commits: Deps, cleanups `119b482`; Deps updates `3e68ace`

## 0.6.10 - 2022-11-13

- Times on the pages are in UTC instead of the server's local time.

Commits: Updates & tweaks `ec34360`

## 0.6.9 - 2022-11-06

- Simplified the parsing of log lines. This broke the dates of `--read-history` until 2.2.0.

Commits: cargo update `2bb4a13`; tweaks `2c8847d`, `5317b20`

## 0.6.8 - 2022-09-15

- Several possible panics are now reported as errors.

Commits: Cleanup logging `f3a3399`; Avoid unwrap() `1480e8d`

## 0.6.7 - 2022-08-16

- Program names have underscores instead of hyphens, such as `irssi_urlharvest`.

Commits: oops `7a83f3b`, `6b38db9`, `589f254`; testing logging `83ae72f`; Tweak logging `9f48ce6`

## 0.6.6 - 2022-08-16

- Uses the released `linemux` 0.2.4 instead of a fork.

Commits: tweaks, update dep `754d657`

## 0.6.5 - 2022-08-14

- The search results are made from templates too. The setting `search_template` is replaced by `tpl_search_index`,
  `tpl_search_result_header`, `tpl_search_result_row` and `tpl_search_result_footer`.
- Fixed log tailing with a patched `linemux`.
- Added page templates `blerp` and `paskat_urlit`.
- Builds with stable Rust again.

Commits: Use templates for all search results html `0b109cf`; Fix templates `1ca28d4`; Use no_escape() `57ade69`; Less
logging `d6fc26d`; Small tweak `882d88b`; cargo updates `96d752f`; use stable rust `1068ee7`; Tweaks, fix linemux
`651571b`

## 0.6.4 - 2022-06-25

- Search results and the `url2` page have buttons to remove a URL and to refresh its title.
- URLs are normalized before fetching, so that international domain names work.

Commits: oops `f61a7ab`, `bd36969`, `1bd7b8b`, `905ebcb`; tweaks `2168060`, `71cde15`, `caf2f84`, `b6e9f26`,
`ae33955`, `8906be3`; Support remove `e2292b9`; Search results support remove `3f13635`; Support title update
`3851ef5`; tweaking `dde1761`; Normalize urls `8b308cc`

## 0.6.2 to 0.6.3 - 2022-06-23

- `urllog-search` was renamed to `urllog-actions`, and got an endpoint for removing URLs.

Commits: Refactoring `521e2c2`; tweaks `ed6217b`; cargo update `bcc20e1`

## 0.6.1 - 2022-06-19

- A URL can end with a closing parenthesis.
- Updated SQLx to 0.6.

Commits: Oops `1548955`, `3d773bc`; cargo update `b109124`; Refactoring `3aee133`, `6817936`, `e2326c3`; tweaks
`bab3ac7`; fix regex `dea78a2`; Updates & tweaks `4c1188d`

## 0.6.0 - 2022-05-09

- **Settings are in a JSON file** instead of command line options.
- Everything lives under `$HOME/urlharvest` instead of `$HOME/urllog`, and database tables have new names. `migrate.sh`
  and `db-migrate` convert an old database.
- Added `url_blacklist` for URLs to be ignored.
- Search returns up to 255 results instead of 100.
- The database is accessed with SQLx, and its schema is managed with migrations.

Commits: tweaks `4be5d9a`, `21191d8`; Use JSON config, prepare for SQLx `63f8e82`; Cleanups `f2c06a0`; Cleanup
`6325160`; Major refactoring `108f260`; Refactoring `1af0558`, `ed6e4aa`, `155fc26`; Better db limit `8832858`; oops
`12f49ad`, `3ae40bc`, `db2e0d7`; Fix search `edd4989`; tweak `c2d92ab`; cargo update `08c96f7`; Add blacklist
`2992cb5`; Version bump `be8522d`

## 0.5.2 to 0.5.5 - 2021-09-29 to 2021-11-03

- Added `install.sh`.
- Moved to the Rust 2021 edition. Internal cleanup and dependency updates.

Commits: Update Tera + tokio `9fac79e`; Tera 1.15 `7f50c98`; tweaks `06e26fe`; cargo update `9af8ef2`; Refactoring
`47e468f`, `f75b455`; installer `688615a`; use anyhow `e76d6e8`

## 0.5.1 - 2021-09-20

- Fixed backlog processing, which skipped the last URLs if fewer than ten were left.

Commits: keywords /o\\ `540f7e1`; Tweak polling `0b794cb`; edit readme `cce4d1e`; Refactoring `e457e5c`; oops haha
`84450c8`; Version bump `980caae`

## 0.5.0 - 2021-09-16

- Added `urllog-search`, a web server for searching by channel, nick, URL and title.
- `urllog-meta` can process a backlog of old URLs.

Commits: Update readme `937a01f`, `c80ea1c`; Add search `99f3e52`; Refactoring `fcf70cc`, `5be01cf`, `a2b2aca`;
Refactoring startup `18999a4`; oops haha `d64447f`; oops `f3c3e39`, `eeac9c8`; str asref `5f6a8be`; logmsg `1c41fec`;
More refactoring `6cff204`; Better descriptions `b127525`

## 0.4.0 - 2021-09-13

- Added `urllog-generator`, which makes HTML pages of the last seven days from Tera templates.

Commits: Merged generator `0e2b044`

## 0.3.0 - 2021-09-13

- The project was renamed from `irssi-urlharvest` to `urlharvest`.
- Added `urllog-meta`, which fetches the title, language and description of each URL.
- Every sighting of a URL is stored, instead of a counter for each channel and URL.
- Failed database writes are retried, and history import is faster thanks to transactions.

Commits: Refactoring `743c0c1`, `9a13d65`; Use transactions `93d24da`; oops `5abc55e`; fmt ftw `214c82a`; cargo update
`50f786f`; db change `08f6f27`; Use stable toolchain `34840e2`; Tweaks `acd0811`; Show insert error `0764b8f`; logmsg
`3ce9f12`; Retry db operations :o `85c4027`; oops logmsg `218fe93`; Retry count `bbfab5b`, `b5860f3`; Add change flag
to db `f09c5b8`; oops sql `1c73c2e`; Optimization `465e15c`; Total Reorganization `424ca41`

## 0.2.0 - 2021-08-12

- The first working version: follows irssi logs and stores the URLs in SQLite.
- Added `--read-history` to import old logs.

Commits: Tailing now `b678871`; It works now. `be955c9`; Production ready `e039a95`; oops `de8682c`, `038a2d9`,
`f62f292`; Refactoring `f589c55`; oops haha `0ffa9d6`; logmsg `2025cd5`; Table change `67c7ba8`

## 0.1.0 - 2021-08-09

- Project skeleton.

Commits: Initial commit `e06ed19`; Starting... `9047967`
