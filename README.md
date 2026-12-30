# Super Speedy Syslog Searcher! (`s4`) <!-- omit in toc -->

Speedily search and merge log messages by datetime.

<!--
TODO: per release

* Must update parameters `branch=` and `version=` per release; replace the version
* Update the performance table comparison.
* Update any new supported features.
-->

<!--
  # PROJECT VERSION LAST PUBLISHED
-->
[![MSRV](https://img.shields.io/crates/msrv/super_speedy_syslog_searcher/0.11.86?logo=rust&logoColor=800000&cacheSeconds=6000&style=flat-square)](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/0.11.86/Cargo.toml#L53)
[![License](https://img.shields.io/crates/l/super-speedy-syslog-searcher?style=flat-square)](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/main/LICENSE.txt)
[![crates.io version](https://img.shields.io/crates/v/super-speedy-syslog-searcher.svg?style=flat-square&logo=rust&logoColor=800000?branch=0.11.86&version=0.11.86)](https://crates.io/crates/super-speedy-syslog-searcher/0.11.86)
[![docs.rs](https://img.shields.io/docsrs/super_speedy_syslog_searcher/0.11.86?badge.svg&style=flat-square&logo=docsdotrs)](https://docs.rs/super_speedy_syslog_searcher/0.11.86/)
[![lib.rs](https://img.shields.io/badge/lib.rs-white?style=flat-square&logoColor=202020&logo=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAACAAAAAgBAMAAACBVGfHAAAAMFBMVEWJiYkCAgJDQ0MnJyf4+PhYWFjn5+c6OjqYmJisrKz29vb6+vrt7e1xcXELDAzExMRum/TtAAAAD3RSTlMD+v36+fntefk0VLCK5q5zTFsnAAABZklEQVQoz2NgYJiTyQACXFvaIXRafmsBkJ7j8kkdLMDy2dA0AMRvFDIHC3A3VqZqMqx2axQKMgQLcDZN2GG+LD9QON7VuIABAqYZ7Rc0anNJUjaACnA3VzUGf3EzUhKHCnB9tkoWNXIxVLKDCjDkqp8QUvzyP8hwAlTgvN16IeUvLoGyMAG2oNkXTd0uWmzZCRXg+fzqY6jhmy0Z4VABzlTNXEEg3xBu6g5x9tspfwVFFWEC61XnuLUK9n9ShrmVu/HLZSF5t49wt3J9jvmopOLRYSQOd5pkhqi9i0ujHkzgvN4xUaWrXxoD4R4OXhIY/M0tSBBuavObj0HfmuVgfAbOJCtnUUG5OTkMcKeZ7xcyX+PWCleyXnTV89X+l42gApyruJsKVvsHqlZC5Zfkx3y85q+oCtPA6S93uTVCMRZuAJdjwXoJ5dgJDAiBCUt0ryP4QFdU5oszIIMV8p8eoAhwFsrBmAC0enH/iMEF5wAAAABJRU5ErkJggg==)](https://lib.rs/crates/super_speedy_syslog_searcher/) <!--
  the embedded PNG data embedded within that URL is from https://lib.rs/favicon.png
-->
[![Bencher](https://api.bencher.dev/v0/projects/super-speedy-syslog-searcher/badge)](https://bencher.dev/console/projects/super-speedy-syslog-searcher/?branch=main)

[![crates.io downloads](https://img.shields.io/crates/d/super-speedy-syslog-searcher.svg?style=flat-square&logo=rust&logoColor=800000)](https://crates.io/crates/super-speedy-syslog-searcher#:~:text=Downloads%20all%20time)
[![crates.io downloads (version)](https://img.shields.io/crates/dv/super_speedy_syslog_searcher/0.11.86?style=flat-square&logo=rust&logoColor=800000)](https://crates.io/crates/super-speedy-syslog-searcher/0.11.86)
[![github downloads](https://img.shields.io/github/downloads/jtmoon79/super-speedy-syslog-searcher/total?style=flat-square&logo=github&logoColor=000000)](https://github.com/jtmoon79/super-speedy-syslog-searcher/releases)
[![github downloads (version)](https://img.shields.io/github/downloads/jtmoon79/super-speedy-syslog-searcher/0.11.86/total?style=flat-square&logo=github&logoColor=000000)](https://github.com/jtmoon79/super-speedy-syslog-searcher/releases/tag/0.11.86)

<!-- [![Build status](https://img.shields.io/github/actions/workflow/status/jtmoon79/super-speedy-syslog-searcher/rust.yml?branch=0.11.84&style=flat-square&logo=github&logoColor=000000)](https://github.com/jtmoon79/super-speedy-syslog-searcher/actions?query=workflow%3Arust) -->
[![coveralls.io](https://img.shields.io/coverallsCoverage/github/jtmoon79/super-speedy-syslog-searcher?style=flat-square&logo=coveralls&logoColor=b94947&branch=0.11.86&version=0.11.86)](https://coveralls.io/github/jtmoon79/super-speedy-syslog-searcher?branch=0.11.86)
[![Commits since](https://img.shields.io/github/commits-since/jtmoon79/super-speedy-syslog-searcher/0.11.86.svg?logo=github&logoColor=000000)](https://github.com/jtmoon79/super-speedy-syslog-searcher/commits/main)
[![CHANGELOG](https://img.shields.io/badge/CHANGELOG-blue?style=flat-square&logo=keep-a-changelog&logoColor=FFFFFF&color=E05735)](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/main/CHANGELOG.md#01186)

_Super Speedy Syslog Searcher_ (`s4`) is a no-setup command-line tool to search
and merge varying log messages from varying log files, sorted by datetime.
Datetime filters may be passed to narrow the search to a datetime range.

`s4` can read standardized log message formats like RFC 3164 and RFC 5424
("syslog"),
Red Hat Audit logs, strace output, dmesg and X.org logs,
and can read many non-standardized ad-hoc log message formats,
including multi-line log messages.
It also parses binary accounting records acct, lastlog, and utmp
(`acct`, `pacct`, `lastlog`, `utmp`, `utmpx`, `wtmp`, `utx.lastlogin`, `failedlogin`),
systemd journal logs (`.journal`),
Windows Event Logs (`.evtx`),
Windows Event Trace Logs (`.etl`),
OneDrive Log files (`.odl`, `.aodl`, `.odlgz`, `.odlsent`),
Apple System Logs (`.asl`),
and Apple Unified Logs (AUL), captured or live.
`s4` can read logs that are compressed (`.bz2`, `.gz`, `.lz4`, `.xz`),
or archived logs (`.tar`, `.zip`).

`s4` aims to be very fast.

---

<!-- TOC generated by Markdown All In One -->

<!-- toc start -->

- [Install](#install)
  - [Install Methods](#install-methods)
    - [easy install](#easy-install)
    - [Manual Download](#manual-download)
    - [`binstall`](#binstall)
    - [`quickinstall`](#quickinstall)
    - [Manual Build](#manual-build)
  - [Optional Allocators](#optional-allocators)
- [Use](#use)
  - [`s4` example uses](#s4-example-uses)
  - [Claude SKILL.md](#claude-skillmd)
  - [`--help`](#--help)
- [About](#about)
  - [Why `s4`?](#why-s4)
  - [Features](#features)
  - [Limitations](#limitations)
  - [Antifeatures](#antifeatures)
  - [Feature Comparisons](#feature-comparisons)
    - [General Features](#general-features)
    - [Text Log Format; Formal DateTime Supported](#text-log-format-formal-datetime-supported)
    - [Binary Log Formats Supported](#binary-log-formats-supported)
    - [Text Logs; Ad-hoc formats](#text-logs-ad-hoc-formats)
    - [Text Logs; encodings](#text-logs-encodings)
    - [Archive Formats Supported](#archive-formats-supported)
  - [Performance Comparisons](#performance-comparisons)
  - [Building locally](#building-locally)
  - [Parsing `.journal` files](#parsing-journal-files)
    - [NixOS](#nixos)
  - [Requesting Support For DateTime Formats; your particular log file](#requesting-support-for-datetime-formats-your-particular-log-file)
  - [Logging Chaos: The Problem `s4` Solves](#logging-chaos-the-problem-s4-solves)
    - [Open-Source Software Examples](#open-source-software-examples)
    - [Commercial Software Examples](#commercial-software-examples)
    - [Summary](#summary)
- [Licenses](#licenses)

<!-- toc end -->

---

## Install

### Install Methods

#### easy install

##### Unix<!-- omit in toc -->

Run the POSIX-compliant shell script [`s4-easy-install.sh`](https://raw.githubusercontent.com/jtmoon79/super-speedy-syslog-searcher/main/tools/s4-easy-install.sh)

```sh
curl -LsSf 'https://raw.githubusercontent.com/jtmoon79/super-speedy-syslog-searcher/main/tools/s4-easy-install.sh' | sh
```

##### Windows<!-- omit in toc -->

On Windows, run the PowerShell script [`s4-easy-install.ps1`](https://raw.githubusercontent.com/jtmoon79/super-speedy-syslog-searcher/main/tools/s4-easy-install.ps1)

```powershell
& ([scriptblock]::Create((irm "https://raw.githubusercontent.com/jtmoon79/super-speedy-syslog-searcher/main/tools/s4-easy-install.ps1")))
```

---

#### Manual Download

You may manually download an `s4` binary file from the [releases page].

Check your target platform:

- Run `rustup.rs` shell script

  ```sh
  curl -LsSf 'https://sh.rustup.rs' | RUSTUP_INIT_SH_PRINT=arch sh
  ```

- Check your platform target by running `rust -vV`.
  It is the `host` field.
  Here is an example output:

  ```text
  $ rust -vV
  rustc 1.88.0 (6b00bc388 2025-06-23)
  binary: rustc
  commit-hash: 6b00bc3880198600130e1cf62b8f8a93494488cc
  commit-date: 2025-06-23
  host: x86_64-unknown-linux-gnu
  release: 1.88.0
  LLVM version: 20.1.5
  ```

[releases page]: https://github.com/jtmoon79/super-speedy-syslog-searcher/releases

---

#### `binstall`

Or try [`binstall`]

```sh
cargo install --locked cargo-binstall
cargo binstall super_speedy_syslog_searcher
```

[`binstall`]: https://github.com/cargo-bins/cargo-binstall/

---

#### `quickinstall`

Or try [`quickinstall`]

```sh
cargo install --locked cargo-quickinstall
cargo quickinstall super_speedy_syslog_searcher
```

Note that `quickinstall` seems to prefer "`musl`" builds.
The `musl` builds are more portable but at some cost to performance.

[_Rust_ must be installed].

[`quickinstall`]: https://github.com/cargo-bins/cargo-quickinstall/

---

#### Manual Build

This project takes tens of minutes to build due to the compile-time regular expressions defined in `subprojects/ere/ere_datetimes_impl/src/ere_datetimes_impl.rs`. It uses a large amount of CPU and RAM during the build.
_Low power CPUs or embedded SoCs may fail to build the project._

To build manually

```sh
cargo install --locked super_speedy_syslog_searcher
```

A C compiler is required. [_Rust_ must be installed].

See further options in section [_Building locally_](#building-locally).

[_Rust_ must be installed]: https://www.rust-lang.org/tools/install

### Optional Allocators

A different allocator can be used by passing a feature flag during the build.
e.g. `--features mimalloc`.

See the [Performance Comparison](#performance-comparison).

#### `mimalloc`, `jemalloc`, or `rpmalloc`<!-- omit in toc -->

[`mimalloc`]

```sh
cargo install --locked super_speedy_syslog_searcher --features mimalloc
```

Error `Bus error` is a known issue on some `aarch64-unknown-linux-gnu` systems.

```sh
$ s4 --version
Bus error
```

Either use [`jemalloc`] or the default System allocator.

<br/>

[`jemalloc`]

```sh
cargo install --locked super_speedy_syslog_searcher --features jemalloc
```

<br/>

[`rpmalloc`]

```sh
cargo install --locked super_speedy_syslog_searcher --features rpmalloc
```

<br/>

[`jemalloc`]: http://jemalloc.net/
[`mimalloc`]: https://microsoft.github.io/mimalloc/bench.html
[`rpmalloc`]: https://crates.io/crates/rpmalloc
[`tcmalloc`]: https://github.com/jmcomets/tcmalloc-rs

<br/>

Here are the packages for building `super_speedy_syslog_searcher`
with `jemalloc`, `mimalloc`, or `rpmalloc` on various Operating Systems.

#### Alpine<!-- omit in toc -->

```sh
apk add gcc make musl-dev
```

#### Debian and Ubuntu<!-- omit in toc -->

```sh
apt install gcc make libc6-dev
```

or

```sh
apt install build-essential
```

#### OpenSUSE<!-- omit in toc -->

```sh
zypper install gcc glibc-devel make
```

#### Red Hat and CentOS<!-- omit in toc -->

```sh
yum install gcc glibc-devel make
```

#### Windows<!-- omit in toc -->

Compiling `mimalloc` on Windows requires `lib.exe` which is part of _Visual Studio Build Tools_.
Instructions at [rustup.rs].

[rustup.rs]: https://rustup.rs/

#### allocator `tcmalloc`<!-- omit in toc -->

Allocator [`tcmalloc`] performs poorer than the system allocator in testing.
See the [Speed Comparison](#speed-comparison).

To install

```sh
cargo install --locked super_speedy_syslog_searcher --features tcmalloc
```

#### Debian and Ubuntu<!-- omit in toc -->

On Ubuntu, `tcmalloc` requires these apt packages

```sh
apt install google-perftools libgoogle-perftools-dev libtcmalloc-minimal4
```

Other platforms have not been checked for use with `tcmalloc`.

---

## Use

`s4` does not have any setup or parsing configuration options.

### `s4` example uses

For example, print all the log messages in syslog files under `/var/log/`

```sh
s4 /var/log
```

<br/>

Print the last 5 minutes of log messages

```sh
s4 /var/log -a=-5m
```

<br/>

On Windows, print the ad-hoc logs under `C:\Windows\Logs`

```powershell
s4.exe C:\Windows\Logs
```

<br/>

On Windows, print all `.log` files under `C:\Windows`
(with the help of Powershell)

```powershell
Get-ChildItem -Filter '*.log' -File -Path "C:\Windows" -Recurse -ErrorAction SilentlyContinue `
  | Select-Object -ExpandProperty FullName `
  | s4.exe -
```

<br/>

On Windows, print the _Windows Event logs_

```powershell
s4.exe C:\Windows\System32\winevt\Logs
```

Print the OneDrive Logs, for the hour of noon yesterday

```powershell
s4.exe ${env:LOCALAPPDATA}\Microsoft\OneDrive -a='-1d!12:00' -b=@+1h
```

<br/>

Print the log messages after January 1, 2022 at 00:00:00

```sh
s4 /var/log -a 20220101
```

<br/>

Print the log messages from January 1, 2022 00:00:00 to January 2, 2022

```sh
s4 /var/log -a 20220101 -b 20220102
```

or

```sh
s4 /var/log -a 20220101 -b @+1d
```

<br/>

Print the log messages on January 1, 2022, from 12:00:00 and
the preceding 5 minutes

```sh
s4 /var/log -a=@-5m -b 20220101T120000
```

<br/>

Print the log messages for the 5 minute period ending 1 minute ago

```sh
s4 /var/log -a=@-5m -b=-1m
```

<br/>

Print the log messages after 12:05 today and before 12:15 today

```sh
s4 /var/log -a 12:05 -b=@+10m
```

<br/>

Print the log messages on the day of January 1 this year

```sh
s4 /var/log -a 01/01 -b=@+1d
```

<br/>

Print the record-keeping log messages from up to a day ago
(with the help of `find`)

```sh
find /var -xdev -type f \( \
    -name 'lastlog' \
    -or -name 'wtmp' \
    -or -name 'wtmpx' \
    -or -name 'utmp' \
    -or -name 'utmpx' \
    -or -name 'acct' \
    -or -name 'pacct' \
  \) \
    2>/dev/null \
    | s4 - -a=-1d
```

<br/>

Print the journal log messages from up to an hour ago, prepending the journal
file name (with the help of `find`)

```sh
find / -xdev -name '*.journal' -type f 2>/dev/null \
    | s4 - -a=-1h -n
```

<br/>

Print the log messages from 10:00 today until 11:05 prepended with UTC datetime

```sh
s4 /var/log -u -a 10:00 -b @+1h5m
```

<br/>

Print the log messages that occurred two days ago from 12:30 to 13:00

```sh
s4 /var/log -a='-2d!12:30' -b @+30m
```

<br/>

Print the log messages that occurred two days ago during the noon hour in
Bengaluru, India (timezone offset +05:30) and prepended with equivalent UTC
datetime

```sh
s4 /var/log -u -a='-2d!12+05:30' -b @+1h
```

<br/>

Process files only modified in the past 24 hours (with the help of `find`),
and print the last 5 minutes.
This is useful for paths with many log files.

```sh
find -mtime 1 -type f | s4 - -a=-5m
```

the equivalent in Powershell

```powershell
Get-ChildItem -File -Recurse -ErrorAction SilentlyContinue `
  | Where-Object { $_.LastWriteTime -gt (Get-Date).AddDays(-1) } `
  | Select-Object -ExpandProperty FullName `
  | s4.exe - -a=-5m
```

<br/>

Count the number of log messages in a log file.
Using ASCII _Record Separator_ `0x1E` as the separator between log messages.

```sh
s4 --separator '\x1E' /var/log/some.log \
  | grep -cFe "$(echo -e '\x1E')"
```

```powershell
((s4.exe C:\Windows\Logs\some.log --separator '\x1E').ToCharArray() `
  | Where-Object { $_ -eq [byte](0x1E) }).Count
```

<br/>

Parse Apple Unified Logs (AUL) on a local Mac

```shell
s4 /var/db
```

Or pass the path of `.logarchive` files.

---

### Claude SKILL.md

After installing `s4`, you can copy the [Claude skill `s4-log-search`] into your project's Claude skills directory `.claude/skills`.

[Claude skill `s4-log-search`]: https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/0.11.84/.claude/skills/s4-log-search/SKILL.md

---

### `--help`

```text
$ s4 --help
Speedily search and merge log messages by datetime.
DateTime filters may be passed to narrow the search.
s4 aims to be very fast.

Usage:
  s4 [OPTIONS] <PATHS>...

Arguments:
  <PATHS>...  Path(s) of log files or directories.
              Directories will be recursed. Symlinks will be followed.
              Paths may also be passed via STDIN, one per line. The user must
              supply argument "-" to signify PATHS are available from STDIN.
              Select a ZIP/TAR member or directory with "archive.zip|member".

Options:

  -a, --after <DT_AFTER>
          DateTime Filter After: print log messages with a datetime that is at
          or after this datetime. For example, "20200102T120000" or "-5d".
          [env: S4_AFTER=]

  -b, --before <DT_BEFORE>
          DateTime Filter Before: print log messages with a datetime that is at
          or before this datetime.
          For example, "2020-01-03T23:00:00.321-05:30" or "@+1d+11h"
          [env: S4_BEFORE=]

  -t, --tz-offset <TZ_OFFSET>
          Default timezone offset for datetimes without a timezone.
          For example, log message "[20200102T120000] Starting service" has a
          datetime substring "20200102T120000".
          That datetime substring does not have a timezone offset
          so this TZ_OFFSET value would be used.
          Example values, "+12", "-0800", "+02:00", or "EDT".
          To pass a value with leading "-" use "=" notation, e.g. "-t=-0800".
          If not passed then the local system timezone offset is used.
          [default: -08:00]
          [env: S4_TZ_OFFSET=]

  -z, --prepend-tz <PREPEND_TZ>
          Prepend a DateTime in the timezone PREPEND_TZ for every line.
          Used in PREPEND_DT_FORMAT.
          [env: S4_PREPEND_TZ=]

  -u, --prepend-utc
          Prepend a DateTime in the UTC timezone offset for every line.
          This is the same as "--prepend-tz Z".
          Used in PREPEND_DT_FORMAT.
          [env: S4_PREPEND_UTC=]

  -l, --prepend-local
          Prepend DateTime in the local system timezone offset for every line.
          This is the same as "--prepend-tz +XX" where +XX is the local system
          timezone offset.
          Used in PREPEND_DT_FORMAT.
          [env: S4_PREPEND_LOCAL=]

  -d, --prepend-dt-format <PREPEND_DT_FORMAT>
          Prepend a DateTime using the strftime format string.
          If PREPEND_TZ is set then that value is used for any timezone offsets,
          i.e. strftime "%z" "%:z" "%Z" values, otherwise the timezone offset value
          is the local system timezone offset.
          [Default: %Y%m%dT%H%M%S%.3f%z]
          [env: S4_PREPEND_DT_FORMAT=]

  -n, --prepend-filename
          Prepend file basename to every line.
          [env: S4_PREPEND_FILENAME=]

  -p, --prepend-filepath
          Prepend file full path to every line.
          [env: S4_PREPEND_FILEPATH=]

  -w, --prepend-file-align
          Align column widths of prepended data.
          [env: S4_PREPEND_FILE_ALIGN=]

      --prepend-separator <PREPEND_SEPARATOR>
          Separator string for prepended data.
          Accepts escapes and hexadecimal escapes; "\0" or "\x00" for the null character.
          [default: :]
          [env: S4_PREPEND_SEPARATOR=]

      --separator <LOG_MESSAGE_SEPARATOR>
          An extra separator string between printed log messages.
          Per log message not per line of text.
          Accepts escapes and hexadecimal escapes; "\0" or "\x00" for the null character.
          [env: S4_SEPARATOR=]

      --journal-output <JOURNAL_OUTPUT>
          The format for .journal file log messages.
          Matches journalctl --output options.
          [default: short]
          [possible values:
            short, short-precise, short-iso, short-iso-precise, short-full,
            short-monotonic, short-unix, verbose, export, cat]
          [env: S4_JOURNAL_OUTPUT=]

  -c, --color <COLOR_CHOICE>
          Choose to print using colors.
          Possible values:
          - always
          - auto
          - never
          - a:      always
          - au:     auto
          - n:      never
          [default: auto]
          [possible values: always, auto, never]
          [env: S4_COLOR=]

      --light-theme
          Print text using darker colors for a lighter terminal background.
          By default, a dark color theme is used (print text with lighter colors).
          Has no effect if --color is not "always" or "auto".
          [env: S4_LIGHT_THEME=]

  -s, --summary
          Print a summary of files processed to stderr.
          Most useful for developers.
          [env: S4_SUMMARY=]

  -h, --help
          Print help

  -V, --version
          Print version


Given a file path, the file format will be processed based on a best guess of
the file name.
If the file format is not guessed then it will be treated as a text file.

Given a directory path, found file names that have well-known non-log file name
extensions will be skipped, e.g. `s4 /tmp` will not process file `/tmp/song.mp3`
but `s4 /tmp/song.mp3` will always attempt to process the file (the file will likely
not be readable).
Same applies to member file of archives: given argument `archive.tar` then member file
`song.mp3` will be skipped whereas `archive.tar|song.mp3` will attempt to process it.
Some effort is made to determine unusual extensions, e.g. `system.log.1` is recognized
as a `.log` file name extension.

File name extensions that are skipped unless passed directly are:
_baseband, _powermanagement, _storedata, 3gp, 7z, a, aac, aux, avi, awk,
bat, bin, bmp, bytecode, bz, c, cab, cat, chm, class,
cmd, conf, config, cpp, css, db-journal, db-shm, db-wal, diagpkg, dll,
docx, dxcache-shm, dxcache-wal, dxcache, dynlib, ear, etag, exe, flac, flv,
gif, gitignore, go, h, h264, hlsl, hpp, htm, html, hyb,
ico, identifier, imagemanifest, ini, installstate, jar, java, jpeg, jpg, keystore,
keystream, lib, library-ms, lnk, lsv, lua, m4b, m4p, m4r, m4v,
manifest, md5, metadata-v2, metadata, mkv, mov, mp3, mp4, msi, mui,
nupkg, o, ogg, opus, otc-shm, otc-wal, pdf, pl, png, properties,
proto, ps1, psd1, py, pyc, raw, rb, regtrans-ms, schema, sh,
sig, so, sock, sql-shm, sql-wal, sql, sqlite-shm, sqlite-wal, sqlite, sqlite3,
svg, sys, tag, tgz, thumb, thumbs, tif, tiff, toml, ttf,
vim, vmoptions, vsix, wallet, war, wasm, wav, webm, webp, wma,
wmv, xhtml, yaml, yml


s4 can process files compressed and named .bz2, .gz, .lz4, .xz, and files
archived within a .tar or .zip file.


DateTime Filters may be strftime specifier patterns:
    "%Y%m%dT%H%M%S*"
    "%Y-%m-%dT%H:%M:%S*"
    "%Y-%m-%dT%H:%M:%S*"
    "%Y/%m/%dT%H:%M:%S*"
    "%Y%m%d"
    "%Y-%m-%d"
    "%Y/%m/%d"
    "%m-%d"
    "%H:%M:%S"
    "%H:%M"
    "+%s"

Each trailing * is an optional trailing 3-digit fractional sub-seconds
(milliseconds, ".%3f"), or 6-digit fractional sub-seconds (microseconds, ".%6f"),
and/or timezone ("%z", "%:z", "%::z", or "%Z").

Patterns "%Y" is a 4-digit year, "%m" is a 2-digit month, "%d" is a 2-digit day of month,
"%H" is a 2-digit hour, "%M" is a 2-digit minute, "%S" is a 2-digit second,
".%3f" is a 3-digit fractional sub-second (milliseconds),
".%6f" is a 6-digit fractional sub-second (microseconds),

"%z" is a timezone offset in format "+0900" or "-0900",
"%:z" is a timezone offset in format "+09:00" or "-09:00",
"%::z" is a timezone offset in format "+09:00:00" or "-09:00:00",
"%Z" is a named timezone, e.g. "UTC", "JST", etc.

Pattern "+%s" is Unix epoch timestamp in seconds with a preceding "+".
For example, value "+946684800" is January 1, 2000 at 00:00, GMT.

The date and time separator 'T' may instead be ' '.

DateTime Filters may be custom relative offset patterns:
    "+DwDdDhDmDs!HH:MM:SS" or "-DwDdDhDmDs!HH:MM:SS"

This is a relative offset from now.
With a leading "@", the relative offset is from the other argument.

Each lowercase identifier is an offset duration:
"w" is weeks, "d" is days, "h" is hours, "m" is minutes, "s" is seconds.
For example, value "-1w22h" is one week and twenty-two hours in the past.
Value "+30s" is thirty seconds in the future.

The patterns after the "!" are optional clock time overrides.
"HH" is a 2-digit clock hour, "MM" is a 2-digit clock minute, "SS" is a 2-digit
clock second. This forces the clock time on the resulting date.
For example, value "-1w22h!12:34:56" is one week and twenty-two hours in the past
with the clock time overridden to 12:34:56.
Value '+1d!05' is one day in the future with the clock time overridden to 05:00:00.
Value '+1w!05:09' is one week in the future with the clock time overridden to 05:09:00.

Custom relative offset pattern "@+DwDdDhDmDs" and "@-DwDdDhDmDs" is relative
offset from the other datetime.
Arguments "-a 20220102 -b @+1d" are equivalent to "-a 20220102 -b 20220103".
Arguments "-a 20220102 -b @+1w!05:04" are equivalent to
"-a 20220102 -b '20220109 05:04:00'".
Arguments "-a @-6h -b 20220101T120000" are equivalent to
"-a 20220101T060000 -b 20220101T120000".

DateTime Filters with a clock time but without a date are assumed to be today,
e.g. "-a 12:05" is today at time 12:05 in the local timezone.
DateTime Filters with a date but without a clock time are assumed to be that
date at time 00:00:00.000 in the local timezone, e.g. "-a 20220102" is
2022-01-02 at time 00:00:00.000 in the local timezone.

Without a timezone, the Datetime Filter is presumed to be the local
system timezone.

Command-line passed timezones may be numeric timezone offsets,
e.g. "+09:00", "+0900", or "+09", or named timezone offsets, e.g. "JST".
Ambiguous named timezones will be rejected, e.g. "SST".

Resolved values of "--after" and "--before" can be reviewed in
the "--summary" output.


For log files that use datetimestamp without a year, the file Modification Time
will be used to deduce the year of each log message.


--prepend-tz and --dt-offset function independently:
--dt-offset is used to interpret processed log message datetime stamps that
do not have a timezone offset.
--prepend-tz affects what is pre-printed before each printed log message line.


--separator and --prepend-separator accepts backslash escape sequences:
    "\0", "\a", "\b", "\e", "\f", "\n", "\r", "\\", "\t", "\v",
 and "\xhh" where "hh" is a 2-digit hexadecimal value.


Log messages from different files with the same datetime are printed in order
of the arguments from the command-line.


Datetimes printed for .journal file log messages may differ from datetimes
printed by program journalctl.
See Issue #101


DateTime strftime specifiers are described at
https://docs.rs/chrono/latest/chrono/format/strftime/


DateTimes supported are only of the Gregorian calendar.


DateTimes supported language is English.


The user may specify the path to the systemd shared library by setting
environment variable S4_LIBSYSTEMD. This library is used to read
.journal files. Otherwise, s4 will attempt to locate and load
the systemd shared library automatically.


Environment variable S4_BLOCKSZ can be used to set the block size
though it is not recommended.


Environment variable S4_FILE_HANDLE_OPEN_MAX can be used to set the
maximum number of simultaneously open file handles. Defaults to 980.


Is s4 failing to parse a log file? Report an Issue at
https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/new/choose
```

---

## About

### Why `s4`?

_Super Speedy Syslog Searcher_ (`s4`) is meant to aid Engineers in reviewing
varying log files in a datetime-sorted manner.
The primary use-case is to aid investigating problems wherein the time of
a problem occurrence is known and there are many available logs
but otherwise there is little source evidence.

Currently, log file formats vary widely. _Most_ logs are an ad-hoc format.
Even separate log files on the same system for the same service may have
different message formats!
Sorting these logged messages by datetime may be prohibitively difficult.
The result is an engineer may have to "hunt and peck" among many log files,
looking for problem clues around some datetime; so tedious!

Enter _Super Speedy Syslog Searcher_ 🦸 ‼

`s4` will print log messages from multiple log files in datetime-sorted order.
A "window" of datetimes may be passed, to constrain the period of printed
messages. This will assist an engineer that, for example, needs to view all
log messages that occurred two days ago between 12:00 and 12:05 among log files taken from multiple
systems.

The ulterior motive for _Super Speedy Syslog Searcher_ was the [primary
developer](https://github.com/jtmoon79) wanted an excuse to learn rust 🦀,
and wanted to create an open-source tool for a recurring need of some
Software Test Engineers 😄

See the real-world example rationale in the section below,
[_logging chaos: the problem `s4` solves_].

[_logging chaos: the problem `s4` solves_]: #logging-chaos-the-problem-s4-solves

---

### Features

- Parses:
  - Ad-hoc text log messages using <span id="formal-datetimes">formal datetime formats</span>:
    - [Internet Message Format (RFC 2822)]<br/>e.g. _Wed, 1 Jan 2020 22:00:00 PST message…_
    - [The BSD syslog Protocol (RFC 3164)]<br/>e.g. _\<8\>Jan 1 22:00:00 message…_
    - [Date and Time on the Internet: Timestamps (RFC 3339)]<br/>e.g. _2020-01-01T22:00:00-08:00 message…_
    - [The Syslog Protocol (RFC 5424)]<br/>e.g. _2020-01-01T22:00:00-08:00 message…_
    - [ISO 8601]<br/>e.g. _2020-01-01T22:00:00-08:00 message…_, _20200101T220000-0800 message…_, etc. <sup><a href="#f1">\[1\]</a></sup>
  - varying text log messages with ad-hoc datetime formats
    - [Red Hat Audit Log] files
    - [strace] output files with options `-ttt` or `--timestamps`,
      i.e. Unix epoch plus optional milliseconds, microseconds, or nanoseconds
    - [dmesg] style logs
    - [_X.org_] and _lightdm_ style logs
    - multi-line log messages
    - many others...
  - binary user accounting records files
    ([`acct`, `pacct`], [`lastlog`], [`utmp`, `utmpx`])
    from multiple Operating Systems and CPU architectures
  - [Apple System Log] files (`.asl`)
  - [Apple Unified Logs] directories or `.logarchive` (AUL)
  - [Windows Event Log] files (`.evtx`)
  - [Windows Event Trace Log] files (`.etl`)
  - [systemd journal] files with printing options matching [`journalctl`]
  - [OneDrive Log] files (`.odl`, `.aodl`, `.odlgz`, `.odlsent`)
- Inspects `.tar` and `.zip` archive files for parseable log files <sup><a href="#f2">\[2\]</a></sup>
- Can process `.bz2`, `.gz`, `.lz4`, or `.xz` containing log files.
- Tested against "in the wild" log files from varying sources
  (see project path [`./logs/`])
- Prepends datetime and file paths, for easy programmatic parsing or
  visual traversal of varying log messages
- [Comparable speed as GNU `grep` and `sort`](#performance-comparisons)

[`acct`, `pacct`]: https://www.man7.org/linux/man-pages/man5/acct.5.html
[`lastlog`]: https://man.netbsd.org/lastlog.5
[`utmp`, `utmpx`]: https://en.wikipedia.org/w/index.php?title=Utmp&oldid=1143684808#utmpx,_wtmpx_and_btmpx
[dmesg]: https://superuser.com/questions/565927/differences-in-var-log-syslog-dmesg-messages-log-files
[_X.org_]: https://wiki.archlinux.org/title/Xorg#Troubleshooting
[Internet Message Format (RFC 2822)]: https://www.rfc-editor.org/rfc/rfc2822#section-3.3
[The BSD syslog Protocol (RFC 3164)]: https://www.rfc-editor.org/rfc/rfc3164#section-4.1.2
[Date and Time on the Internet: Timestamps (RFC 3339)]: https://www.rfc-editor.org/rfc/rfc3339#section-5.8
[The Syslog Protocol (RFC 5424)]: https://www.rfc-editor.org/rfc/rfc5424#section-6.2.3
[ISO 8601]: https://en.wikipedia.org/w/index.php?title=ISO_8601&oldid=1113067353#General_principles
[Red Hat Audit Log]: https://access.redhat.com/documentation/en-us/red_hat_enterprise_linux/6/html/security_guide/sec-understanding_audit_log_files
[strace]: https://www.man7.org/linux/man-pages/man1/strace.1.html
[Apple Unified Logs]: https://developer.apple.com/documentation/os/logging
[Apple System Log]: https://kb.binalyze.com/air/features/acquisition/acquisition-profiles/macos-collections/apple-system-logs-asl
[OneDrive Log]: https://support.microsoft.com/en-us/topic/understanding-the-user-activity-logs-report-80d0b3b1-1ee3-4777-8c68-6c0dedf1f980
[Windows Event Log]: https://learn.microsoft.com/en-us/windows/win32/wes/windows-event-log
[Windows Event Trace Log]: https://learn.microsoft.com/en-us/windows-hardware/test/wpt/opening-and-analyzing-etl-files-in-wpa
[systemd journal]: https://systemd.io/JOURNAL_FILE_FORMAT/
[`journalctl`]: https://www.man7.org/linux/man-pages/man1/journalctl.1.html
[`./logs/`]: https://github.com/jtmoon79/super-speedy-syslog-searcher/tree/main/logs

#### File name guessing<!-- omit in toc -->

Given a file path, `s4` will attempt to parse it. The type of file must be in
the name. Guesses are made about files with non-standard names.

For example, standard file name `utmp` will always be treated as a `utmp` record
file. But non-standard name `log.utmp.1` is guessed to be a `utmp` record file.
Similar guesses are applied to `lastlog`, `wtmp`, `acct`, `pacct`,
`journal`, and `evtx` files.
When combined with compression or archive file name extensions,
e.g. `.bz2`, `.gz`, `.lz4`, or `.xz`, then `s4` makes a best attempt at
guessing the compression or archive type and the file within the archive based
on the name.
For example, `user.journal.gz` is guessed to be a systemd journal file within a
gzip compressed file. However, if that same file is named something unusual like
`user.systemd-journal.gz` then it is guessed to be a text log file within a gzip
compressed file.

When a file type cannot be guessed then it is treated as a text log file.
For example, a file name `unknown` is not any obvious type so it is attempted to be parsed as a text log file.

`tar` and `zip` files are inspected for parseable files.<sup><a href="#f2">\[2\]</a></sup>
Directories and symbolic links within archives are skipped; encrypted ZIP members
are not supported.

#### Directory walks<!-- omit in toc -->

Given a directory path, `s4` will walk the directory and all subdirectories and
follow symbolic links and cross file system paths.
`s4` will ignore files with extensions that are known to be non-log files.
For example, files with extensions `.dll`, `.mp3`, `.png`, or `.so`, are
unlikely to be log files and so are not processed.

So given a file `/tmp/file.mp3`, an  invocation of `s4 /tmp` will not attempt
to process `file.mp3`. An invocation of `s4 /tmp/file.mp3` will attempt to
process `file.mp3`. It will be treated as a text log file (and will likely not contain any log messages).

#### Multiple platforms<!-- omit in toc -->

See the latest [release] for pre-compiled binaries.

[release]: https://github.com/jtmoon79/super-speedy-syslog-searcher/releases/latest

### Limitations

- Cannot process multi-file `.gz` files (only processes first stream found).
  ([Issue #8])
- Cannot process multi-file `.xz` files (only processes first stream found).
  ([Issue #11])
- <span id="f1"><sup>\[1\]</sup></span> ISO 8601
  - ISO 8601 forms recognized (using [ISO descriptive format])
    - `YYYY-MM-DDThh:mm:ss`
    - `YYYY-MM-DDThhmmss`
    - `YYYYMMDDThhmmss`
    (may use date-time separator character `'T'` or character blank space `' '`)
  - ISO 8601 forms not recognized:
    - Absent seconds
    - [_Ordinal dates_], i.e. "day of the year", format `YYYY-DDD`, e.g. `"2022-321"`
    - [_Week dates_], i.e. "week-numbering year", format `YYYY-Www-D`, e.g. `"2022-W25-1"`
    - times [without minutes and seconds] (i.e. only `hh`)
- <span id="f2"><sup>\[2\]</sup></span> Cannot process archive files or compressed files within
  other archive files or compressed files ([Issue #14])<br/>
  e.g. cannot process `logs.tar.xz`, `logs.zip.gz`, nor file `log.gz` within `logs.tar` or `logs.zip`
- OneDrive Log files (`.odl`, `.odlgz`, `.aodl`, `.odlsent`) are parsed natively.
  ODL versions 2 and 3 are supported, including internal gzip
  after the ODL header. Events are buffered and sorted by timestamp.
  Unknown parameter layouts remain undecoded; recognized UTF-8 string parameters
  are extracted with their original bytes retained by the parser.
  Legacy `ObfuscationStringMap.txt` and version-1 JSON `general.keystore`
  companions are discovered beside the original log (also within TAR and ZIP archives),
  including `EncryptionKeyStoreCopy/general.keystore`. Protected strings require
  the matching originating map/key. Archived logs look for companions inside
  the same archive, not beside the archive on disk.
- `.etl` files are parsed natively. Events with self-describing TraceLogging
  metadata and kernel `EventTrace` header events are fully decoded. Events that
  require an external manifest or WPP `.tmf`/`.pdb` files are printed with their
  header fields and a hexadecimal payload.

[Issue #8]: https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/8
[Issue #11]: https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/11
[Issue #14]: https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/14
[Issue #86]: https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/86
[ISO descriptive format]: https://en.wikipedia.org/w/index.php?title=ISO_8601&oldid=1114310323#Calendar_dates
[_Ordinal dates_]: https://en.wikipedia.org/w/index.php?title=ISO_8601&oldid=1114310323#Ordinal_dates
[_Week dates_]: https://en.wikipedia.org/w/index.php?title=ISO_8601&oldid=1114310323#Week_dates
[without minutes and seconds]: https://en.wikipedia.org/w/index.php?title=ISO_8601&oldid=1114310323#Times

### Antifeatures

- Entire `.bz2` files are read once before processing ([Issue #300])
- Entire `.lz4` files are read once before processing ([Issue #293])
- Ad-hoc text log files without a year in the date are read once before
  processing.
- Entire `.evtx` files are read into memory before printing ([Issue #86])
- Entire [user accounting record files, `utmp`, are read into memory] before printing
- Entire `.asl` (Apple System Logs), `.etl` (Windows Event Trace Logs), and `.odl*` (OneDrive Logs) are read into memory before printing ([Issue #559])

[user accounting record files, `utmp`, are read into memory]: https://docs.rs/super_speedy_syslog_searcher/0.6.70/s4lib/readers/fixedstructreader/struct.FixedStructReader.html#summary-of-operation
[Issue #293]: https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/293
[Issue #300]: https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/300
[Issue #559]: https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/559

<br/>

---

### Feature Comparisons

|Symbol| |
|-     |-|
|✔     |_Yes_  |
|⬤     |_Most_  |
|◒     |_Some_ |
|✗     |_No_   |
|+     |_with an accompanying program_ |
|!     |_with user input_                 |
|‼     |_with complex user input_         |

#### General Features

<div style="font-size: %80">

|Project                         |Program(s)           |Source              |CLI|TUI|Interactive|live tail|merge varying log formats|datetime search range|
|-                               |-                    |-                   |-  |-  |-          |-        |-                        |-                    |
|[_Super Speedy Syslog Searcher_]|`s4`                 |Rust                |✔  |✗ |✗          |✗       |✔                        |✔                    |
|[GNU coreutils]                 |`grep \| sort`       |C                   |✔  |✗ |✗          |+<br/>`tail`|✗                    |‼                    |
|[systemd]                       |`journalctl`         |C                   |✔  |✗ |✗          |✔       |✗                        |✔                    |
|[_tstack/lnav_]                 |`lnav`               |C++                 |✔  |✔ |✔          |✔       |✔                        |‼                    |
|[_ptmcg/logmerger_]             |`logmerger`          |Python              |✔  |✔ |✔          |✗       |‼                        |✔                    |
|[_Textualize/toolong_]          |`tl`                 |Python              |✔  |✔ |✔          |✔       |✗                        |✗                    |
|[_dogoncouch/logdissect_]       |`logdissect`         |Python              |✔  |✗ |✗          |✗       |✗                        |✗                    |
|[_williballenthin/python-evtx_] |`evtx_dump.py`       |Python              |✔  |✗ |✗          |✗       |✗                        |✗                    |
|[crate _evtx_]                  |`evtx_dump`          |Rust                |✔  |✗ |✗          |✗       |✗                        |✗                    |
|[_EvtxECmd_]                    |`EvtxECmd`           |C#/<br/>.NET        |✔  |✗ |✗          |✗       |✗                        |✗                    |
|[_Windows Commands_]            |`tracerpt.exe`       |C                   |✔  |✗ |✗          |✗       |✗                        |✗                    |
|[`Get-WinEvent`]                |`Get-WinEvent`       |Powershell/<br/>.NET|✔  |✗ |✗          |✗       |✗                        |!                    |
|[_ydkhatri/OneDrive_]           |`odl.py`             |Python              |✔  |✗ |✗          |✗       |✗                        |✗                    |
|[_Beercow/OneDriveExplorer_]    |`OneDriveExplorer`   |Python              |✔  |✗ |✗          |✗       |✗                        |✗                    |
|[_mandiant/macos-UnifiedLogs_]  |`unifiedlog_iterator`|Rust                |✔  |✗ |✗          |✗       |✗                        |✗                    |

[_Super Speedy Syslog Searcher_]: https://github.com/jtmoon79/super-speedy-syslog-searcher/
[GNU coreutils]: https://www.gnu.org/software/coreutils/
[systemd]: https://github.com/systemd/systemd
[_tstack/lnav_]: https://github.com/tstack/lnav
[_ptmcg/logmerger_]: https://github.com/ptmcg/logmerger
[_Textualize/toolong_]: https://github.com/Textualize/toolong
[_dogoncouch/logdissect_]: https://github.com/dogoncouch/logdissect
[_williballenthin/python-evtx_]: https://github.com/williballenthin/python-evtx
[crate _evtx_]: https://crates.io/crates/evtx
[_EvtxECmd_]: https://github.com/EricZimmerman/evtx
[_Windows Commands_]: https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/tracerpt
[`Get-WinEvent`]: https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.diagnostics/get-winevent
[_ydkhatri/OneDrive_]: https://github.com/ydkhatri/OneDrive/blob/main/odl.py
[_Beercow/OneDriveExplorer_]: https://github.com/Beercow/OneDriveExplorer
[_mandiant/macos-UnifiedLogs_]: https://github.com/mandiant/macos-UnifiedLogs

</div>

---

#### Text Log Format; Formal DateTime Supported

<div style="font-size: %80">

|Program                   |RFC 2822|RFC 3164|RFC 3339|RFC 5424|ISO 8601|
|-                         |-       |-       |-       |-       |-       |
|`s4`                      |✔      |✔       |✔       |✔      |✔       |
|`grep \| sort`            |✗      |‼        |!       |!       |!       |
|`lnav`                    |‼       |✔       |✔       |✔       |✔      |
|`logmerger`               |✗      |✗       |!       |!       |◒       |
|`tl`                      |✗      |✗       |✔       |✔      |✔       |

</div>

<!--
  TODO: confirm lnav does not or does not _merge_ these RFC "out of the box"
-->

<sup style="font-size: xx-small">• [RFC 2822]: _Internet Message Format: Date and Time Specification_; e.g. _Wed, 1 Jan 2020 22:00:00 PST message…_</sup>

<sup style="font-size: xx-small">• [RFC 3164]: _The BSD syslog Protocol: HEADER Part of a syslog Packet_; e.g. _\<8\>Jan 1 22:00:00 message…_</sup>

<sup style="font-size: xx-small">• [RFC 3339]: _Date and Time on the Internet: Internet Date/Time Format_; e.g. _2020-01-01T22:00:00-08:00 message…_</sup>

<sup style="font-size: xx-small">• [RFC 5424]: _The Syslog Protocol: TIMESTAMP_; e.g. _2020-01-01T22:00:00-08:00 message…_</sup>

<sup style="font-size: xx-small">• [ISO 8601]: _Data elements and interchange formats – Information interchange – Representation of dates and times_; e.g. _2020-01-01T22:00:00-08:00 message…_, _20200101T220000-0800 message…_, etc.</sup>

[RFC 2822]: https://www.rfc-editor.org/rfc/rfc2822#section-3.3
[RFC 3164]: https://www.rfc-editor.org/rfc/rfc3164#section-4.1.2
[RFC 3339]: https://www.rfc-editor.org/rfc/rfc3339#section-5.8
[RFC 5424]: https://www.rfc-editor.org/rfc/rfc5424#section-6.2.3

<!--
XXX: I could not get `logdissect.py` to work for any "parser" for any standard RFC log file.
```bash
  for logfile in ./logs/standards/*.log ; do
    for lp in ciscoios emerge linejson sojson syslog syslogiso syslognohost tcpdump webaccess windowsrsyslog ; do
      (set -x;
      logdissect -p $lp $logfile) 2>/dev/null
    done
  done
```
-->

---

#### Binary Log Formats Supported

<div style="font-size: %80">

|Program        |journal|`acct`/<br/>`lastlog`/<br/>`utmp`|`.evtx`|`.pcap`/`.pcapng`|`.jsonl`|`.asl`|`.etl`|`.odl`|AUL|
|-              |-      |-                                |-      |-                |-       |-     |-     |-     |-  |
|`s4`           |✔      |✔                                |✔      |[✗](https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/255)|✔|✔|✔|✔|✔|
|`grep \| sort` |✗      |✗                                |✗      |✗                |✗       |✗     |✗     |✗     |✗   |
|`journalctl`   |✔      |✗                                |✗      |✗                |✗       |✗     |✗     |✗     |✗   |
|`lnav`         |✗      |✗                                |✗      |✔                |✗       |✗     |✗     |✗     |✗   |
|`logmerger`    |✗      |✗                                |✗      |✔                |✗       |✗     |✗     |✗     |✗   |
|`tl`           |✗      |✗                                |✗      |✗                |✔       |✗     |✗     |✗     |✗   |
|`evtx_dump.py` |✗      |✗                                |✔      |✗                |✗       |✗     |✗     |✗     |✗   |
|`evtx_dump`    |✗      |✗                                |✔      |✗                |✗       |✗     |✗     |✗     |✗   |
|`ExtxECmd`     |✗      |✗                                |✔      |✗                |✗       |✗     |✗     |✗     |✗   |
|`tracerpt.exe` |✗      |✗                                |✗      |✗                |✗       |✗     |✔     |✗     |✗   |
|`Get-WinEvent` |✗      |✗                                |✗      |✗                |✗       |✗     |✔     |✗     |✗   |
|`odl.py`       |✗      |✗                                |✗      |✗                |✗       |✗     |✗     |✔     |✗   |
|`OneDriveExplorer`|✗   |✗                                |✗      |✗                |✗       |✗     |✗     |✔     |✗   |
|`unifiedlog_iterator`|✗|✗                                |✗      |✗                |✗       |✗     |✗     |✗     |✔   |

</div>

<br/>

#### Text Logs; Ad-hoc formats

<div style="font-size: %80">

|Program        |Ad-hoc text formats|Red Hat<br/>Audit Log|strace|Apache<br/>Common<br/>Log Format|dmesg|
|-              |-                  |-                    |-     |-                               |-    |
|`s4`           |✔                  |✔                   |✔     |✔                              |✔    |
|`grep \| sort` |‼                  |!                    |✔     |‼                               |!    |
|`lnav`         |‼                  |‼                    |‼     |✔                               |✗    |
|`logmerger`    |‼                  |‼                    |✔     |‼                               |✗    |
|`tl`           |✗                  |✗                   |✗     |✔                               |✗    |

</div>

All programs besides `s4` fail to merge different text log formats.

<br/>

#### Text Logs; encodings

<div style="font-size: %80">

|Program        |UTF-8|UTF-16LE|UTF-16LE BOM|UTF-16BE|UTF-16BE BOM|UTF-32LE|UTF-32LE BOM|UTF-32BE|UTF-32BE BOM|
|-              |-    |-       |-           |-       |-           |-       |-           |-       |-           |
|`s4`           |✔    |✔       |✔           |✔       |✔           |✔       |✔           |✔       |✔           |
|`grep \| sort` |✔    |✗       |✗           |✗       |✗           |✗       |✗           |✗       |✗           |
|`lnav`         |✔    |✗       |✗           |✗       |✗           |✗       |✗           |✗       |✗           |
|`logmerger`    |✔    |✗       |✗           |✗       |✗           |✗       |✗           |✗       |✗           |
|`tl`           |✔    |✔       |✔           |✔       |✔           |✔       |✔           |✔       |✔           |

</div>

---

#### Archive Formats Supported

Archive formats automatically inspected for parseable logs:

<div style="font-size: %80">

|Program        |`.gz`     |`.lz`  |`.lz4`   |`.bz`    |`.bz2`       |`.xz`   |`.tar`|`.zip`|
|-              |-         |-      |-        |-        |-            |-       |-     |-     |
|`s4`           |✔         |[✗](https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/128)|✔|✗|✔|✔|✔|✔|
|`grep \| sort` |+`zgrep`  |+`lz`  |+`lz4`   |+`bzip`  |+`bzip2`     |+`xz`   |✗     |✗     |
|`journalctl`   |✗         |✗      |✗        |✗        |✗            |✗       |✗     |✗     |
|`lnav`†        |✔         |✔      |✔        |?        |✔            |✔       |✔     |✔     |
|`logmerger`    |✔         |✗      |✗        |✗        |✗            |✗       |✗     |✗     |
|`tl`           |✔         |✗      |✗        |✔        |✔            |✗       |✗     |✗     |
|`logdissect`   |✔         |✗      |✗        |✗        |✗            |✗       |✗     |✗     |
|`evtx_dump.py` |✗         |✗      |✗        |✗        |✗            |✗       |✗     |✗     |
|`evtx_dump`    |✗         |✗      |✗        |✗        |✗            |✗       |✗     |✗     |
|`ExtxECmd`     |✗         |✗      |✗        |✗        |✗            |✗       |✗     |✗     |
|`tracerpt.exe` |✗         |✗      |✗        |✗        |✗            |✗       |✗     |✗     |
|`Get-WinEvent` |✗         |✗      |✗        |✗        |✗            |✗       |✗     |✗     |
|`odl.py`       |✗         |✗      |✗        |✗        |✗            |✗       |✗     |✗     |
|`OneDriveExplorer`|✗      |✗      |✗        |✗        |✗            |✗       |✗     |✗     |

</div>

The `.gz`, `.lz`, `.lz4`, `.bz`, `.bz2`, and `.xz` columns refer to individual compressed files.
The `.tar` and `.zip` columns refer to archives whose members are inspected.

† `lnav` requires a build with [libarchive support](https://docs.lnav.org/en/stable/usage.html)
to extract archives and load their files.

---

### Performance Comparisons

Using `hyperfine` for measurements.
Run on AMD Ryzen 7 9700X 8-Core Processor with 16 cores.

#### Text log comparison<!-- omit in toc -->

A comparison of merging [ten large contrived log files](https://github.com/jtmoon79/super-speedy-syslog-searcher/tree/0.11.84/tools/compare-log-mergers).
The ten log files have 5000 single-line log messages, 2158138 bytes (≈2.1 MB) each,
with high-plane unicode.
There is filtering on a a range of datetime values that prints 1800 single-line
log messages.

Here are two typical log messages from a contrived log file:

```text
2000-01-01T00:00:01 0001 A 😁😂😃😄😅😆😇😈😉😊😋😌😍😎😏😐😑😒😓😔😕😖😗😘😙😚😛😜😝😞😟😠😡😢😣😤😥😦😧😨😩😪😫😬😭😮😯😰😱😲😳😴😵😶😷😸😹😺😻😼😽😾😿🙀🙁🙂🙃😀😁
2000-01-01T00:00:02 0002 A 😂😃😄😅😆😇😈😉😊😋😌😍😎😏😐😑😒😓😔😕😖😗😘😙😚😛😜😝😞😟😠😡😢😣😤😥😦😧😨😩😪😫😬😭😮😯😰😱😲😳😴😵😶😷😸😹😺😻😼😽😾😿🙀🙁🙂🙃😀😁😂😃
```

<!--
Table generated with `tools/compare-log-mergers/compare.sh`
-->

<div style="font-size: 70%">

|Program    |Version|Profile             |Allocator|Platform                 |CPU Target|CPU Features                                                                                                                                                 |Opt Level|Wall Clock ̅𝓍 (ms)|𝓍 peak RSS (kB)|̅𝓍 CPU cycles (M)|
|:---       |:---   |:---                |:---     |:---                     |:---      |:---                                                                                                                                                         |:---     |---:             |---:           |---:            |
|`s4`       |0.11.86|release             |system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |3        |342.9 ± 7.9      |22037.3        |1387.610        |
|`s4`       |0.11.86|release_O0_cgu1     |system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |0        |510.5 ± 5.1      |42994.9        |6558.877        |
|`s4`       |0.11.86|release_O0_cgu512_pa|system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |0        |515.9 ± 3.7      |42991.6        |6783.572        |
|`s4`       |0.11.86|release_O1_cgu1     |system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |1        |350.6 ± 4.6      |21264.8        |1774.104        |
|`s4`       |0.11.86|release_O1_cgu256_pa|system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |1        |368.8 ± 3.8      |22168.4        |2067.982        |
|`s4`       |0.11.86|release_O1_cgu512_pa|system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |1        |365.0 ± 4.6      |22242.9        |2072.635        |
|`s4`       |0.11.86|release_O2_cgu1     |system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |2        |340.6 ± 3.9      |21586.7        |1408.367        |
|`s4`       |0.11.86|release_O2_cgu256_pa|system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |2        |345.9 ± 1.3      |21788.3        |1468.831        |
|`s4`       |0.11.86|release_O2_cgu512_pa|system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |2        |346.5 ± 3.1      |21939.0        |1465.982        |
|`s4`       |0.11.86|release_O3_cgu1_pa  |system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |3        |338.4 ± 6.8      |21907.0        |1385.760        |
|`s4`       |0.11.86|release_O3_cgu256_pa|system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |3        |342.9 ± 3.6      |22018.5        |1439.032        |
|`s4`       |0.11.86|release_O3_cgu512_pa|system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |3        |345.0 ± 3.9      |21963.6        |1471.315        |
|`s4`       |0.11.86|release_Opt0        |system   |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |0        |543.3 ± 4.4      |44493.2        |7818.666        |
|`s4`       |0.11.86|jemalloc            |jemalloc |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |3        |336.9 ± 7.8      |28451.6        |1370.173        |
|`s4`       |0.11.86|mimalloc            |mimalloc |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |3        |344.2 ± 2.4      |71607.9        |1397.798        |
|`s4`       |0.11.86|rpmalloc            |rpmalloc |x86_64-unknown-linux-gnu |default   |fxsr,sse,sse2                                                                                                                                                |3        |346.6 ± 1.4      |36019.4        |1370.985        |
|`s4`       |0.11.86|x86_64-v2-musl      |system   |x86_64-unknown-linux-musl|x86-64-v2 |cmpxchg16b,crt-static,fxsr,<br/>popcnt,sse,sse2,<br/>sse3,sse4.1,sse4.2,<br/>ssse3                                                                           |3        |419.1 ± 5.0      |20131.0        |1523.832        |
|`s4`       |0.11.86|x86_64-v3-musl      |system   |x86_64-unknown-linux-musl|x86-64-v3 |avx,avx2,bmi1,bmi2,<br/>cmpxchg16b,crt-static,f16c,<br/>fma,fxsr,lzcnt,<br/>movbe,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave                   |3        |417.2 ± 2.4      |21119.0        |1548.991        |
|`s4`       |0.11.86|x86_64-v4-musl      |system   |x86_64-unknown-linux-musl|x86-64-v4 |avx,avx2,avx512bw,<br/>avx512cd,avx512dq,avx512f,<br/>avx512vl,bmi1,bmi2,<br/>cmpxchg16b,crt-static,f16c,<br/>fma,fxsr,lzcnt,<br/>movbe,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave|3|416.3 ± 2.9|21109.1|1551.640|
|`s4`       |0.11.86|x86_64-gnu-v2       |system   |x86_64-unknown-linux-gnu |x86-64-v2 |cmpxchg16b,fxsr,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3                                                                                                |3        |343.5 ± 1.9      |22046.3        |1410.491        |
|`s4`       |0.11.86|x86_64-gnu-v3       |system   |x86_64-unknown-linux-gnu |x86-64-v3 |avx,avx2,bmi1,bmi2,<br/>cmpxchg16b,f16c,fma,fxsr,lzcnt,<br/>movbe,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave                                   |3        |341.4 ± 2.8      |22546.8        |1377.656        |
|`s4`       |0.11.86|x86_64-gnu-v4       |system   |x86_64-unknown-linux-gnu |x86-64-v4 |avx,avx2,<br/>avx512bw,avx512cd,avx512dq,avx512f,avx512vl,<br/>bmi1,bmi2,cmpxchg16b,<br/>f16c,fma,fxsr,lzcnt,movbe,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave|3|339.6 ± 4.9|22628.8        |1384.682        |
|`grep+sort`|3.11   |                    |         |x86_64                   |          |                                                                                                                                                             |         |45.1 ± 0.6       |12282.3        |207.690         |
|`lnav`     |0.11.2 |                    |         |x86_64                   |          |                                                                                                                                                             |         |110.0 ± 3.6      |7422.0         |409.091         |
|`logmerger`|0.13.0 |                    |         |Python 3.12.3            |          |                                                                                                                                                             |2        |275.8 ± 21.8     |78081.2        |1232.530        |

</div>

<sup style="font-size: xxx-small">• _Mean_ is mean runtime in milliseconds</sup>
<sup style="font-size: xxx-small">• _Max RSS_ is maximum Resident Set Size in Kilobytes</sup>

Run on Ubuntu 26 on WSL.

##### ETL performance comparison<!-- omit in toc -->

Input: `logs/programs/Event_Trace_Log/PITR/PointInTimeRestore.etl`

<div style="font-size: 70%">

| Program      | Version      | Profile              | Allocator | Platform               | CPU Features                                                                                                                                       | Opt Level | Wall Clock (ms) |
| ------------ | ------------ | -------------------- | --------- | ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- | --------- | --------------: |
| s4           | 0.11.86      | mimalloc             | mimalloc  | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |    13.03 ± 0.99 |
| s4           | 0.11.86      | release              | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |    12.72 ± 0.52 |
| s4           | 0.11.86      | release_O0_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 0         |    16.99 ± 1.12 |
| s4           | 0.11.86      | release_O0_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 0         |    18.25 ± 1.24 |
| s4           | 0.11.86      | release_O1_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 1         |    14.64 ± 1.08 |
| s4           | 0.11.86      | release_O1_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 1         |    16.18 ± 0.84 |
| s4           | 0.11.86      | release_O1_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 1         |    16.67 ± 0.60 |
| s4           | 0.11.86      | release_O2_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 2         |    15.04 ± 0.84 |
| s4           | 0.11.86      | release_O2_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 2         |    16.53 ± 1.99 |
| s4           | 0.11.86      | release_O2_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 2         |    18.56 ± 3.92 |
| s4           | 0.11.86      | release_O3_cgu1_pa   | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |    14.13 ± 0.50 |
| s4           | 0.11.86      | release_O3_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |    14.96 ± 0.88 |
| s4           | 0.11.86      | release_O3_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |    14.58 ± 0.91 |
| s4           | 0.11.86      | release_Opt0         | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 0         |    18.63 ± 0.79 |
| s4           | 0.11.86      | rpmalloc             | rpmalloc  | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |    13.68 ± 0.48 |
| s4           | 0.11.86      | x86_64-msvc-v2       | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3                                                                                           | 3         |    17.47 ± 2.69 |
| s4           | 0.11.86      | x86_64-msvc-v3       | system    | x86_64-pc-windows-msvc | avx,avx2,<br/>bmi1,bmi2,cmpxchg16b,<br/>f16c,fma,fxsr,<br/>lzcnt,movbe,<br/>popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave                                             | 3         |    14.10 ± 1.42 |
| s4           | 0.11.86      | x86_64-msvc-v4       | system    | x86_64-pc-windows-msvc | avx,avx2,<br/>avx512bw,avx512cd,avx512dq,<br/>avx512f,avx512vl,<br/>bmi1,bmi2,<br/>cmpxchg16b,<br/>f16c,fma,fxsr,<br/>lzcnt,movbe,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave | 3         |    12.31 ± 0.65 |
| tracerpt.exe | 10.0.26100.1 |                      |           | Windows                |                                                                                                                                                    |           |   111.27 ± 6.84 |
| Get-WinEvent | 7.6.11       |                      |           | pwsh                   |                                                                                                                                                    |           |  427.21 ± 10.83 |

</div>

`Get-WinEvent` timings include PowerShell startup.

Run on Windows 11 Pro.

[tracerpt.exe]: https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/tracerpt
[`Get-WinEvent`]: https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.diagnostics/get-winevent?view=powershell-7.6

##### EVTX performance comparison<!-- omit in toc -->

<div style="font-size: 70%">

| Program          | Version   | Profile              | Allocator | Platform               | CPU Features                                                                                                                                       | Opt Level | Wall Clock (ms) |
| ---------------- | --------- | -------------------- | --------- | ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- | --------- | --------------: |
| s4               | 0.11.86   | mimalloc             | mimalloc  | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |    11.31 ± 0.48 |
| s4               | 0.11.86   | release              | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |    10.31 ± 0.74 |
| s4               | 0.11.86   | release_O0_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 0         |    13.41 ± 0.44 |
| s4               | 0.11.86   | release_O0_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 0         |    13.96 ± 0.48 |
| s4               | 0.11.86   | release_O1_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 1         |     9.34 ± 0.39 |
| s4               | 0.11.86   | release_O1_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 1         |     9.84 ± 0.31 |
| s4               | 0.11.86   | release_O1_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 1         |    10.30 ± 0.48 |
| s4               | 0.11.86   | release_O2_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 2         |     9.75 ± 0.28 |
| s4               | 0.11.86   | release_O2_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 2         |     9.65 ± 0.77 |
| s4               | 0.11.86   | release_O2_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 2         |     9.53 ± 0.40 |
| s4               | 0.11.86   | release_O3_cgu1_pa   | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |     8.95 ± 0.27 |
| s4               | 0.11.86   | release_O3_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |     9.29 ± 0.37 |
| s4               | 0.11.86   | release_O3_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |     8.79 ± 0.22 |
| s4               | 0.11.86   | release_Opt0         | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 0         |    13.11 ± 0.64 |
| s4               | 0.11.86   | rpmalloc             | rpmalloc  | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |    10.51 ± 0.65 |
| s4               | 0.11.86   | x86_64-msvc-v2       | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3                                                                                           | 3         |     9.31 ± 0.55 |
| s4               | 0.11.86   | x86_64-msvc-v3       | system    | x86_64-pc-windows-msvc | avx,avx2,<br/>bmi1,bmi2,<br/>cmpxchg16b,f16c,fma,fxsr,<br/>lzcnt,movbe,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave                                             | 3         |     9.31 ± 0.51 |
| s4               | 0.11.86   | x86_64-msvc-v4       | system    | x86_64-pc-windows-msvc | avx,avx2,<br/>avx512bw,avx512cd,avx512dq,avx512f,avx512vl,<br/>bmi1,bmi2,<br/>cmpxchg16b,<br/>f16c,fma,fxsr,<br/>lzcnt,movbe,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave | 3         |     9.29 ± 0.37 |
| evtx_dump.py     | 0.8.1     |                      |           | Python 3.13.14         |                                                                                                                                                    | 2         |  442.51 ± 11.14 |
| evtx_dump (Rust) | 0.18.0    |                      |           | Windows                |                                                                                                                                                    |           |     6.39 ± 0.25 |
| EvtxECmd         | 2026.12.0 |                      |           | .NET                   |                                                                                                                                                    |           |   355.55 ± 5.17 |

</div>

Run on Windows 11 Pro.

[evtx_dump.py]: https://github.com/williballenthin/python-evtx/tree/v0.7.4
[evtx_dump]: https://github.com/omerbenamram/evtx/releases/tag/v0.15.1
[EvtxECmd]: https://github.com/EricZimmerman/evtx/releases/tag/2026.10.0

##### OneDrive Log performance comparison<!-- omit in toc -->

Input: `logs/programs/OneDrive/Local/Microsoft/OneDrive/logs/Personal/SyncEngine-2025-12-21.1217.11144.2.odl`

<div style="font-size: 70%">

| Program                | Version    | Profile              | Allocator | Platform               | CPU Features                                                                                                                                       | Opt Level | Wall Clock (ms)   |
| ---------------------- | ---------- | -------------------- | --------- | ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- | --------- | ----------------: |
| s4                     | 0.11.86    | mimalloc             | mimalloc  | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |      21.91 ± 1.07 |
| s4                     | 0.11.86    | release              | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |      21.29 ± 0.98 |
| s4                     | 0.11.86    | release_O0_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 0         |      40.80 ± 2.55 |
| s4                     | 0.11.86    | release_O0_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 0         |      41.88 ± 3.08 |
| s4                     | 0.11.86    | release_O1_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 1         |      25.49 ± 3.47 |
| s4                     | 0.11.86    | release_O1_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 1         |      24.50 ± 1.52 |
| s4                     | 0.11.86    | release_O1_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 1         |      23.16 ± 1.14 |
| s4                     | 0.11.86    | release_O2_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 2         |      22.50 ± 1.28 |
| s4                     | 0.11.86    | release_O2_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 2         |      21.75 ± 0.42 |
| s4                     | 0.11.86    | release_O2_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 2         |      21.03 ± 0.98 |
| s4                     | 0.11.86    | release_O3_cgu1_pa   | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |      20.95 ± 0.64 |
| s4                     | 0.11.86    | release_O3_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |      20.84 ± 0.52 |
| s4                     | 0.11.86    | release_O3_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |     25.97 ± 15.85 |
| s4                     | 0.11.86    | release_Opt0         | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 0         |      38.00 ± 1.07 |
| s4                     | 0.11.86    | rpmalloc             | rpmalloc  | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,sse,sse2,sse3                                                                                                                      | 3         |      22.25 ± 0.87 |
| s4                     | 0.11.86    | x86_64-msvc-v2       | system    | x86_64-pc-windows-msvc | cmpxchg16b,<br/>fxsr,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3                                                                                           | 3         |      21.46 ± 0.50 |
| s4                     | 0.11.86    | x86_64-msvc-v3       | system    | x86_64-pc-windows-msvc | avx,avx2,<br/>bmi1,bmi2,<br/>cmpxchg16b,f16c,fma,fxsr,<br/>lzcnt,movbe,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave                                             | 3         |      20.50 ± 0.44 |
| s4                     | 0.11.86    | x86_64-msvc-v4       | system    | x86_64-pc-windows-msvc | avx,avx2,<br/>avx512bw,avx512cd,avx512dq,avx512f,avx512vl,<br/>bmi1,bmi2,<br/>cmpxchg16b,f16c,fma,fxsr,<br/>lzcnt,movbe,popcnt,<br/>sse,sse2,sse3,sse4.1,sse4.2,ssse3,<br/>xsave | 3         |      20.67 ± 0.69 |
| odl.py                 | 2.0        |                      |           | Python 3.13.14         |                                                                                                                                                    | 2         |     239.34 ± 6.64 |
| OneDriveExplorer (CLI) | 2026.12.08 |                      |           | Python 3.13.14         |                                                                                                                                                    |           | 10086.03 ± 227.34 |

</div>

Run on Windows 11 Pro.

[odl.py]: https://github.com/ydkhatri/OneDrive/tree/9ad135ecf56cd2086256cf8440b98b5eaa50c0ab
[OneDriveExplorer]: https://github.com/Beercow/OneDriveExplorer

##### archived performance measurements<!-- omit in toc -->

See more performance measurements in the [`releases`] directory.

[`releases`]: https://github.com/jtmoon79/super-speedy-syslog-searcher/tree/main/releases

---

### Building locally

First see section [_manual build_].

Environment variables affecting builds:

- `S4_BUILD_REGEX` for building selected regular expressions
  - `S4_BUILD_REGEX=1` builds regular expression with ID `1`
  - `S4_BUILD_REGEX=3,7-21` builds regular expressions with IDs `3`, `7` through `21` inclusive
  - `S4_BUILD_REGEX=ALL` builds all regular expressions
  - If `S4_BUILD_REGEX` is not set then all regular expressions are built. Unless
    - files `./S4_BUILD_REGEX` and `./subprojects/ere/ere_datetimes_impl/S4_BUILD_REGEX` exist, in which case those files are read for the regular expression IDs to build.
    e.g.

    ```shell
    echo '5-7' | tee ./subprojects/ere/ere_datetimes_impl/S4_BUILD_REGEX S4_BUILD_REGEX
    ```

- `S4_BUILD_REGEX_PRINT=1` for progress building regular expressions.
- `S4_BUILD_PRINT=1` for other informative messages from various `build.rs` code.
- `S4_BUILD_TIMESTAMP` can be set to any string to override the build-time datetime.
  Allows for idempotent builds. Changing this environment variable triggers a rebuild.
  Build metadata embedded in `--version` is refreshed when Git metadata or other build inputs change.

Search code for `DATETIME_PARSE_DATAS_LEN_MAX` for the last possible regular expression ID.

You can view the optimization phases with `htop`:

1. enable _Show custom thread names_
2. set a filter `rustc|cargo`

[_manual build_]: #manual-build

### Parsing `.journal` files

Requires `libsystemd` to be installed to use `libsystemd.so` at runtime.

#### NixOS

On NixOS, the `libsystemd` library is in the Nix store.
Set `S4_LIBSYSTEMD` to its path in your NixOS configuration, typically `/etc/nixos/configuration.nix`.
For example:

```text
{ pkgs, ... }:
{
  programs.nix-ld.enable = true;
  programs.nix-ld.libraries = [
    pkgs.stdenv.cc.cc.lib
    pkgs.systemd
  ];
  environment.variables.S4_LIBSYSTEMD = "${pkgs.systemd}/lib/libsystemd.so";
}
```

Run `sudo nixos-rebuild switch` and then run `s4` again.

Note that `musl` builds do not support dynamic loading ([`dlopen`]). To allow dynamic loading of
`libsystemd`, you must use a `gnu` build.

[`dlopen`]: https://www.man7.org/linux/man-pages/man3/dlopen.3.html

### Requesting Support For DateTime Formats; your particular log file

If you have found a log file that _Super Speedy Syslog Searcher_ does not parse
then you may create a [new Issue type _Feature request (datetime format)_].

Here is [an example user-submitted Issue].

[new Issue type _Feature request (datetime format)_]: https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/new/choose
[an example user-submitted Issue]: https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/81

### "syslog" And Other Project Definitions<!-- omit in toc -->

#### syslog<!-- omit in toc -->

In this project, the term "_syslog_" is used generously to refer to any
log message that has a datetime stamp on the first line of log text.

Technically, "_syslog_" is [defined among several RFCs]
proscribing fields, formats, lengths, and other technical constraints.
In this project, the term "_syslog_" is interchanged with "_log_".

The term "_sysline_" refers to a one log message which may comprise
multiple text lines.

See [docs section _Definitions of data_] for more project definitions.

[defined among several RFCs]: https://en.wikipedia.org/w/index.php?title=Syslog&oldid=1219545533#Internet_standard_documents
[docs section _Definitions of data_]: https://docs.rs/super_speedy_syslog_searcher/latest/s4lib/data/index.html

#### log message<!-- omit in toc -->

A "log message" is a single log entry for any type of logging scheme;
an entry in a utmpx file, an entry in a systemd journal, an entry in a
Windows Event Log, a formal RFC 5424 syslog message, or an ad-hoc log message.

---

### Logging Chaos: The Problem `s4` Solves

In practice, most log file formats are an ad-hoc format. And among formally
defined log formats, there are many variations. The result is merging varying
log messages by datetime is prohibitively tedious.
If an engineer is investigating a problem that is symptomatic among many log
files then the engineer must "hunt and peck" among those many log files.
Log files can not be merged for a single coherent view.

The following real-world example log files are available in project directory
`./logs`.

#### Open-Source Software Examples

##### nginx Webserver<!-- omit in toc -->

For example, the open-source nginx web server
[logs access attempts in an ad-hoc format] in the file `access.log`

```text
192.168.0.115 - - [08/Oct/2022:22:26:35 +0000] "GET /DOES-NOT-EXIST HTTP/1.1" 404 0 "-" "curl/7.76.1" "-"
```

which is an entirely dissimilar log format to the neighboring nginx log file,
`error.log`

```text
2022/10/08 22:26:35 [error] 6068#6068: *3 open() "/usr/share/nginx/html/DOES-NOT-EXIST" failed (2: No such file or directory), client: 192.168.0.115, server: _, request: "GET /DOES-NOT-EXIST HTTP/1.0", host: "192.168.0.100"
```

nginx is following the bad example set by the Apache Web Server.

##### Debian 11<!-- omit in toc -->

Here are log snippets from a Debian 11 host.

file `/var/log/alternatives.log`

```text
update-alternatives 2022-10-10 23:59:47: run with --quiet --remove rcp /usr/bin/ssh
```

file `/var/log/dpkg.log`

```text
2022-10-10 15:15:02 upgrade gpgv:amd64 2.2.27-2 2.2.27-2+deb11u1
```

file `/var/log/dmesg`

```text
[    0.000000] Booting Linux on physical CPU 0x0000000000 [0x410fd034]
```

file `/var/log/kern.log`

```text
Oct 10 23:07:16 debian11-b kernel: [    0.10034] Linux version 5.10.0-11-amd64
```

file `/var/log/unattended-upgrades/unattended-upgrades-shutdown.log`

```text
2022-10-10 23:07:16,775 WARNING - Unable to monitor PrepareForShutdown() signal, polling instead.
```

##### Binary Files<!-- omit in toc -->

And then there are binary files, such as the `wtmp` file on Linux and other
Unix Operating Systems.
Using tool `utmpdump`, a `utmp` record structure is converted to text like:

```text
[7] [12103] [ts/0] [user] [pts/0] [172.1.2.1] [172.1.2.2] [2023-03-05T23:12:36,270185+00:00]
```

And from a _systemd_ `.journal` file, read using `journalctl`

```text
Mar 03 10:26:10 host systemd[1]: Started OpenBSD Secure Shell server.
░░ Subject: A start job for unit ssh.service has finished successfully
░░ Defined-By: systemd
░░ Support: http://www.ubuntu.com/support
░░
░░ A start job for unit ssh.service has finished successfully.
░░
░░ The job identifier is 120.
Mar 03 10:31:23 host sshd[4559]: Accepted login for user1 from 172.1.2.1 port 51730 ssh2
```

Try merging those two log messages by datetime using GNU `grep`, `sort`, `sed`,
or `awk`!

Additionally, if the `wtmp` file is from a different architecture
or Operating System, then the binary record structure is likely not parseable
by the resident `utmpdump` tool. What then!?

#### Commercial Software Examples

Commercial software and computer hardware vendors nearly always use
ad-hoc log message formatting that is even more unpredictable among each log
file on the same system.

##### Synology DiskStation<!-- omit in toc -->

Here are log file snippets from a Synology DiskStation host.

file `DownloadStation.log`

```text
2019/06/23 21:13:34	(system) trigger DownloadStation 3.8.13-3519 Begin start-stop-status start
```

file `sfdisk.log`

```text
2019-04-06T01:07:40-07:00 dsnet sfdisk: Device /dev/sdq change partition.
```

file `synobackup.log`

```text
info	2018/02/24 02:30:04	SYSTEM:	[Local][Backup Task Backup1] Backup task started.
```

(yes, those are tab characters)

##### Mac OS 12<!-- omit in toc -->

Here are log file snippets from a Mac OS 12.6 host.

file `/var/log/system`

```text
Oct 11 15:04:55 localhost syslogd[110]: Configuration Notice:
	ASL Module "com.apple.cdscheduler" claims selected messages.
	Those messages may not appear in standard system log files or in the ASL database.
```

file `/var/log/wifi`

```text
Thu Sep 21 23:05:35.850 Usb Host Notification NOT activated
```

file `/var/log/fsck_hs.log`

```text
/dev/rdisk2s2: fsck_hfs started at Thu Sep 21 21:31:05 2023
  QUICKCHECK ONLY; FILESYSTEM CLEAN
```

file `/var/log/anka.log`

```text
Fri Sep 22 00:06:05 UTC 2023: Checking /Library/Developer/CoreSimulator/Volumes/watchOS_20S75...
```

file `/var/log/displaypolicyd.log`

```text
2023-09-15 04:26:56.330256-0700: Started at Fri Sep 15 04:26:56 2023
```

file `/var/log/com.apple.xpc.launchd/launchd.log.1`

```text
2023-10-26 16:56:23.287770 <Notice>: swap enabled
```

file `/var/log/asl/logs/aslmanager.20231026T170200+00`

```text
Oct 26 17:02:00: aslmanager starting
```

Did you also notice how the log file _names_ differ in unexpected ways?

##### Microsoft Windows 10<!-- omit in toc -->

Here are log snippets from a Windows 10 host.

file `${env:SystemRoot}\debug\mrt.log`

```text
Microsoft Windows Malicious Software Removal Tool v5.83, (build 5.83.13532.1)
Started On Thu Sep 10 10:08:35 2020
```

file `${env:SystemRoot}\comsetup.log`

```text
COM+[12:24:34]: ********************************************************************************
COM+[12:24:34]: Setup started - [DATE:05,27,2020 TIME: 12:24 pm]
```

file `${env:SystemRoot}\DirectX.log`

```text
11/01/19 20:03:40: infinst: Installed file C:\WINDOWS\system32\xactengine2_1.dll
```

file `${env:SystemRoot}/Microsoft.NET/Framework/v4.0.30319/ngen.log`

```text
09/15/2022 14:13:22.951 [515]: 1>Warning: System.IO.FileNotFoundException: Could not load file or assembly
```

file `${env:SystemRoot}/Performance/WinSAT/winsat.log`

```text
68902359 (21103) - exe\logging.cpp:0841: --- START 2022\5\17 14:26:09 PM ---
68902359 (21103) - exe\main.cpp:4363: WinSAT registry node is created or present
```

(yes, it reads hour `14`, and `PM`…  🙄)

#### Summary

This chaotic logging approach is typical of commercial and open-source software,
__*AND IT'S A MESS!*__
Attempting to merge log messages by their natural sort mechanism,
a datetime stamp, is difficult to impossible.

Hence the need for _Super Speedy Syslog Searcher_! 🦸
`s4` merges varying log files into a single coherent datetime-sorted log.

[logs access attempts in an ad-hoc format]: https://docs.nginx.com/nginx/admin-guide/monitoring/logging/#setting-up-the-access-log

---

## Further Reading<!-- omit in toc -->

- [`CHANGELOG.md`]
- [`Extended-Thoughts.md`]

[`CHANGELOG.md`]: ./CHANGELOG.md
[`Extended-Thoughts.md`]: ./Extended-Thoughts.md

## Licenses

- Code in this repository is licensed under [the MIT License](./LICENSE.txt).
- Some code under `subprojects/ere` is [licensed under the MIT License](https://github.com/2kai2kai2/ere/blob/9ae714909f24e025612e385419af17aaed843a60/LICENSE).
- Code under `src/subprojects/lzma_rs` is [licensed under the MIT License](https://github.com/gendx/lzma-rs/blob/1f14478def43b8ea0d27a6b3db88bb307aafd18a/LICENSE).
- Code under `src/subprojects/rust_lzxpress` is [licensed under the MIT License](src/subprojects/rust_lzxpress/LICENSE).

## Stargazers<!-- omit in toc -->

[![Stargazers over time](https://starchart.cc/jtmoon79/super-speedy-syslog-searcher.svg?variant=adaptive)](https://starchart.cc/jtmoon79/super-speedy-syslog-searcher)

---

<a href="https://stackexchange.com/users/216253/">
<img src="https://stackexchange.com/users/flair/216253.png" width="208" height="58" alt="profile for @JamesThomasMoon on Stack Exchange, a network of free, community-driven Q&amp;A sites" title="profile for @JamesThomasMoon on Stack Exchange, a network of free, community-driven Q&amp;A sites" />
</a>
