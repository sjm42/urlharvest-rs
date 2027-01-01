# urlharvest

A URL harvester for IRC that works by tailing [irssi](https://irssi.org/) log files on disk. No IRC bot needed.

URLs are picked from the chat logs, stored in PostgreSQL with their channel, nick and time, completed with page titles,
and published as HTML pages and a searchable web UI.

## Features

- **Follows irssi logs live**, and can import old logs with their original dates
- **Fetches the title, language and description** of each page, without letting posted URLs reach your internal network
- **Shows YouTube video titles** and **previews of public X and Twitter posts**
- **Uses Open Graph titles** for Instagram posts and Reels
- **Generates static HTML pages** of the last seven days, per channel or combined, from your own templates and in the
  timezone of your choice
- **Search** by channel, nick, URL and title, with wildcards
- **Remove a URL or refresh its title** from the web page
- **Light and dark themes** that follow the browser's preference
- **Updates at once**, using PostgreSQL notifications instead of polling
- **Regular expressions in the configuration** define the log format and what counts as a URL, and unwanted URLs can be
  blacklisted

## Contents

- [How It Works](#how-it-works)
- [Installation](#installation)
- [Configuration](#configuration)
- [Usage](#usage)
- [Web Server Setup](#web-server-setup)
- [Behavior in Detail](#behavior-in-detail)
- [Database](#database)
- [Templates](#templates)
- [Migrating from SQLite](#migrating-from-sqlite)
- [Development](#development)
- [License](#license)

See [CHANGELOG.md](CHANGELOG.md) for what has changed and for upgrade notes.

## How It Works

Four programs run side by side and cooperate through the database:

1. **irssi_urlharvest** tails the irssi log files using [linemux](https://crates.io/crates/linemux), and stores every
   URL it finds.
2. **urllog_meta** wakes up when a URL has no metadata yet and stores the page metadata, YouTube title or X post preview.
3. **urllog_generator** wakes up when there is something new to show, and generates the HTML pages from
   [Tera](https://keats.github.io/tera/) templates.
4. **urllog_actions** is an [Axum](https://github.com/tokio-rs/axum) web server for searching, removing URLs and
   refreshing metadata. Its pages are [Handlebars](https://crates.io/crates/handlebars) templates.

A fifth program, **migrate_db**, is a one-time tool for [moving old data from SQLite](#migrating-from-sqlite).

## Installation

You need:

- The stable Rust toolchain, and a C compiler for some of the dependencies
- A PostgreSQL server with a database created, for example with `createdb url`
- irssi writing one log file per channel, such as `#channel.log`
- `rsync` for the commands below
- A web server that can require a login, see [Web Server Setup](#web-server-setup)

Build the programs and install the four services to `$HOME/urlharvest/bin/`:

```bash
cargo build --release
./install.sh
```

Copy the browser assets and the templates, in this order also when upgrading, as the pages rely on the assets:

```bash
mkdir -p "$HOME/urlharvest/config" "$HOME/urlharvest/templates" "$HOME/urlharvest/html/static"
rsync -a static/ "$HOME/urlharvest/html/static/"
rsync -a templates/ "$HOME/urlharvest/templates/"
```

On the first installation, copy the example configuration too, and edit it as needed:

```bash
cp config/urlharvest.json "$HOME/urlharvest/config/"
```

Most of the page templates are for specific channels. Keep the ones you want, see [Templates](#templates).

## Configuration

All programs read the same JSON file, by default `$HOME/urlharvest/config/urlharvest.json`. Start from the example in
[`config/urlharvest.json`](config/urlharvest.json). All fields are required.

| Field | Description |
|---|---|
| `irc_log_dir` | Directory containing the irssi log files |
| `db_url` | PostgreSQL connection string, such as `postgres:///url` |
| `template_dir` | Directory of the Tera (`.tera`) and Handlebars (`.hbs`) templates |
| `template_timezone` | [IANA name](https://en.wikipedia.org/wiki/List_of_tz_database_time_zones) of the timezone of each generated page, such as `"url.html": "Europe/Helsinki"`. `*` is the default for the others |
| `html_dir` | Output directory for the generated pages |
| `regex_log` | Regex for log file names. Capture group 1 is the channel name |
| `regex_nick` | Regex for the nick on a log line, in capture group 1 |
| `regex_url` | Regex for URLs on a log line, in capture group 1 |
| `search_listen` | Address and port of the search server |
| `tpl_search_*` | File names of the four Handlebars templates |
| `url_blacklist` | URLs starting with any of these are ignored |

The three directories can use environment variables and `~`, such as `$HOME/irclogs`.

### Database connection security

TLS is used if the server offers it. To require it and to verify the server's certificate and host name, add
`sslmode=verify-full` to `db_url`, and for a private CA also `sslrootcert` with the path of its PEM certificate. Use
`sslmode=disable` to skip TLS.

PostgreSQL and HTTPS connections use rustls with AWS-LC, which supports the hybrid post-quantum key exchange
`X25519MLKEM768`.

## Usage

Run all four programs, for example as systemd services or in tmux:

```bash
irssi_urlharvest
urllog_meta
urllog_generator
urllog_actions
```

The database tables are created and updated automatically at startup.

| Option | Description |
|---|---|
| `-c`, `--config-file <path>` | Use another configuration file |
| `-v`, `--verbose` | Log informational messages. Only errors are logged by default |
| `-d`, `--debug` | Log debug messages, including the configuration with `db_url` |
| `-t`, `--trace` | Log everything |
| `-r`, `--read-history` | `irssi_urlharvest`: import the existing logs first, then continue live |
| `-m`, `--meta-backlog` | `urllog_meta`: fetch all missing metadata, oldest first, and exit |

Use `--read-history` only once, as importing the same logs again stores the same URLs again. `--meta-backlog` is
optional, as `urllog_meta` also catches up on its own, newest first.

## Web Server Setup

> **`urllog_actions` has no authentication of its own.** Anyone who can reach it can search and delete URLs. Keep it on
> the loopback or a private interface, and require a login on the web server in front of it.

The scripts and links on the pages expect this layout:

| Path | Served from |
|---|---|
| `/url2/` | `html_dir`, including its `static/` directory |
| `/url2/search/` | Proxied to `/` of `urllog_actions`, without the `/url2/search` prefix |

The page `url2.html` has buttons for removing and refreshing, so protect it as well. The other generated pages have
none. As they use relative links, the same directory can also be served at another path, such as `/url/`. If you need
other paths for the search, change them in `static/url-actions.js`.

The search server answers these GET requests:

| Path | Action |
|---|---|
| `/` | Search page |
| `/search?chan=&nick=&url=&title=` | Search results as an HTML table. All four parameters are required, but can be empty |
| `/remove_url?id=` | Delete the URL and all its sightings |
| `/remove_meta?id=` | Delete the metadata of the sighting, so that it is fetched again |

As removing works with plain GET requests, a login alone does not prevent another site from triggering them in the
browser of someone who is logged in (CSRF). Take this into account in the access policy.

## Behavior in Detail

### Harvesting

- Log files are looked up at startup. Restart `irssi_urlharvest` after joining a new channel.
- URLs are stored as posted. Those that are malformed, are not HTTP or HTTPS, or exceed 2048 bytes are skipped.
- The program stops with an error if reading logs or writing to the database fails, so let a service manager restart
  it. Inserts are not retried, as that could store duplicates.
- History is imported in transactions of 1024 log lines. If the import fails, the completed ones remain.
- The dates of history are in the timezone of the process. Set `TZ` if the logs come from elsewhere. Times that occur
  twice when daylight saving ends are taken as the first one.

### Metadata

- Only public HTTP and HTTPS addresses are fetched, without embedded credentials. This is checked for DNS answers and
  redirects too, and HTTP proxies set in the environment are ignored.
- Certificates are verified, and only HTTP/1.1 is used, as some sites have trouble with HTTP/2.
- A fetch can take ten seconds and follow five redirects. Reads are limited to the first 1 MiB. Ordinary pages are
  read as text or XHTML, with `(N/A)` used as the title for unsupported content types.
- For public `x.com` and `twitter.com` posts, `urllog_meta` sends a canonical URL containing the post ID to
  `publish.x.com`. It uses the author and a plain-text excerpt from the oEmbed response as the title.
- For YouTube watch, Shorts, live, embed and `youtu.be` links, `urllog_meta` sends a canonical URL containing the
  video ID to `www.youtube.com/oembed` and uses the returned title. The lookup works without an API key.
- Language and description are stored as `(N/A)` for successful oEmbed lookups.
- For Instagram posts and Reels, `urllog_meta` prefers the page's Open Graph title (`og:title`). If it is missing,
  blank or a generic Instagram title, it uses the HTML title.
- Titles are limited to 400 bytes, language tags to 128 and descriptions to 4096.
- A failed fetch is stored with the error as its title. Use the refresh button to retry a failed fetch or update
  any previously processed link.
- Run only one `urllog_meta` at a time.

### Pages and search

- A URL appears on the pages and in search only after its metadata has been stored, even if fetching failed.
- Pages show URLs seen in the last seven days. Changes within two seconds are handled in one round.
- Search is case insensitive, finds matches anywhere in the text, and understands the wildcards `*` and `?`. It returns
  up to 255 URLs, the latest first. Times are in UTC.
- A URL seen several times is shown once, with its most recently fetched title. The title filter applies to that title
  only. The counts cover the sightings that match the other filters.

## Database

The schema is managed with [SQLx migrations](https://docs.rs/sqlx/latest/sqlx/migrate/index.html) in `migrations/`.

- **url** has a row for each sighting: `(id, seen, channel, nick, url)`, where `seen` is a Unix timestamp
- **url_meta** has the metadata of a sighting: `(id, url_id, lang, title, descr)`

When `sjmb` shares this database with `url_log_metadata` enabled, `urllog_meta` fetches metadata for sightings that
the bot recorded without a preview.

Triggers send notifications of changes to two channels:

| Channel | Sent on | Listened to by |
|---|---|---|
| `url_db_changed` | Any change to either table | `urllog_meta` |
| `url_pages_changed` | The same, except for new rows in `url` | `urllog_generator` |

Both programs also check the current state at startup and after reconnecting, so nothing is missed. Each program uses up
to four connections, and statements time out in five seconds.

## Templates

`urllog_generator` makes a page of every `.tera` file in the template directory: `url.html.tera` becomes `url.html`.
Restart it after changing the templates. Those in this repository are examples to start from: `url.html.tera` shows all
channels, `url2.html.tera` adds the nicks, channels and buttons, and the others show one channel each.

These variables are available. All but the first three are arrays of strings, with an item for each row:

| Variable | Content |
|---|---|
| `last_change` | Time when the page was generated |
| `n_rows`, `uniq_n_rows` | Number of rows in the arrays below |
| `id`, `seen_first`, `seen_last`, `seen_cnt`, `channel`, `nick`, `url`, `title` | One row for each channel and URL |
| `uniq_id`, `uniq_seen_first`, ... `uniq_title` | The same fields, with one row for each URL across all channels |

The values are already HTML-escaped, and times are in the timezone set for the page.

The search UI uses the four `.hbs` templates named in the configuration: the search page, and the header, row and footer
of the results.

Both kinds of pages share the files in `static/`: `theme.css` and `theme.js` for the layout and themes, and
`url-actions.js` for searching and the buttons.

## Migrating from SQLite

Versions before 1.4.0 kept their data in SQLite. To move it to PostgreSQL:

1. Stop all the programs.
2. If the data is from before version 0.6.0, in `$HOME/urllog/data/urllog2.db`, run `./migrate.sh`. It makes a copy
   with the current table names in `$HOME/urlharvest/data/url.db`. It needs the `sqlite3` command.
3. Set `db_url` in the configuration to a new, empty PostgreSQL database.
4. Go to the directory that contains `url.db` and run `migrate_db` there. `install.sh` does not install it, so use the
   one in `target/release/` of this repository.

If anything fails, nothing is imported.

## Development

Run these before submitting changes:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features
cargo test
```

The database tests are run separately, against a disposable PostgreSQL database:

```bash
createdb urlharvest_test
URLHARVEST_TEST_DATABASE_URL=postgres:///urlharvest_test cargo test -- --ignored
```

See [AGENTS.md](AGENTS.md) for the project structure and conventions.

## License

Licensed under either the [MIT license](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option.
