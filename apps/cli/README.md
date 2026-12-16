# gource-online

Watch your git repository's history grow, commit by commit, in your browser:
[Gource](https://gource.io) compiled to WebAssembly, running on your own computer.

Start in a **trusted neutral folder** outside all projects, including their parents'
npm workspaces. Use a clean shell with trusted Node.js 18.18+, npm and git on PATH.
Pass your local checkout as one argument. For example, from that folder run

```
npx --offline -y gource-online@0.2.0-beta.12 --no-open "/path/to/my repo"
```

On a cache miss, get approval before downloading this exact version. To keep the checkout
path out of the download step, first run `npx -y --ignore-scripts gource-online@0.2.0-beta.12 --version`
in the neutral folder **only after approval**. Then retry offline. Use the printed local
link on this computer. Keep it private and press Ctrl+C when done.

npm chooses settings, packages and commands before the CLI starts. Running inside a
checkout can select its own copy even with a version pin. `--prefix` alone is insufficient.
The CLI also resolves git and the optional browser opener outside the checkout, skipping
relative paths and npm bins. This assumes trusted tools, environment, cache and Git metadata.
Git reads configuration and can consult attributes and mailmaps. Use a trusted local clone
with the needed objects already present. This command is no sandbox for a hostile Git directory.

An agent can follow the Gource Online skill to view a selected repository in an isolated
browser, or record a requested MP4 and verify the saved file. Give it an approved private
destination outside the checkout. It must ask before any download you have not authorized.
`--output` saves a sensitive history file for later playback. It never makes a video.

The command reads commit history with `git log` and serves the player from `127.0.0.1`.
Omit `--no-open` to open your default browser. The examples below show
that mode.

Before reading the history, the CLI explains what goes into the log. It then prints the link
(on a line of its own) and keeps serving until you press Ctrl+C. In a terminal each step shows
its state as a mark: a spinner with the counts while git runs, a green tick once the history is
read, a green dot while the server runs:

```

  ◆ Gource Online 0.2.0-beta.12

  Your history stays on this computer.
  • Git reads commit metadata and may use configuration and .mailmap.
  • The log includes names, emails, dates, subjects and file paths.
  • The log excludes source file contents.
  • Shows the log in your browser from 127.0.0.1. Nothing is uploaded.
  • Inspect the code: https://github.com/joe-byounghern-kim/gource-online

  ✓ Read the history of /home/you/your-repository
    456 commits, 204.0 KB, 2024-03-01 to 2026-11-17

  ● Gource is running at:

  http://127.0.0.1:60766/#src=%2F5538af5c08b44aae2f1d65d366ae5277%2Fyour-repository.gitlog&title=your-repository

  Opening it in your browser. Press Ctrl+C to stop.

  Public repositories and sign-in features: https://gource.online

  ○ Stopped.
```

Anywhere else it is the text below, all of it ASCII, and this text does not change with the marks.
Piped or redirected, with `NO_COLOR` set, `FORCE_COLOR=0` or `TERM=dumb`, it has no escape codes
at all. A terminal that takes colour but cannot draw the marks (the Linux console, the classic
Windows console, a session whose locale is not UTF-8) gets the same text with bold headings and
the counts updating in place. A `FORCE_COLOR` set by a CI service or a test runner does not add
codes to piped output. The link itself is never styled.

```
gource-online 0.2.0-beta.12

Your history stays on this computer.
  - Git reads commit metadata and may use configuration and .mailmap.
  - The log includes names, emails, dates, subjects and file paths.
  - The log excludes source file contents.
  - Shows the log in your browser from 127.0.0.1. Nothing is uploaded.
  - Inspect the code: https://github.com/joe-byounghern-kim/gource-online

Reading the history of /home/you/your-repository
  456 commits, 204.0 KB, 2024-03-01 to 2026-11-17

Gource is running at:

  http://127.0.0.1:60766/#src=%2F5538af5c08b44aae2f1d65d366ae5277%2Fyour-repository.gitlog&title=your-repository

Opening it in your browser. Press Ctrl+C to stop.

Public repositories and sign-in features: https://gource.online
```

Errors go to standard error: what happened, then what to do.

```
  ✗ /home/you is not inside a git repository.
    Pass the repository path from a trusted neutral folder.
```

As plain text, the first line starts with the command's name:

```
gource-online: /home/you is not inside a git repository.
Pass the repository path from a trusted neutral folder.
```

Ctrl+C stops it while it reads the history and while it serves, and it ends by itself: under `npx`
too, where npm passes the signal on a second time. Pressing it again later ends it there. While
`--output` writes the file, the file is saved first.

Exit status: 0 when Ctrl+C stops the server or after `--output`; 1 when it cannot run (no git, no
repository, no commits, the port is taken, git failed); 2 for an unknown option or argument. When
Ctrl+C stops it before the history is read, it ends by that signal, as a command that does not
handle the key would: a shell shows 130, and a script stops there.

A control character in a folder's name is printed as `?`, so a name cannot recolour the terminal
or draw a line of its own.

## What it reads, and where it goes

- **What:** for each commit, the author's and committer's names and emails, the time, the subject, AI
  co-author trailers (`Co-authored-by`, `Made-with`) and the paths it added, changed or
  deleted. Git can use `.mailmap` for the display name (`%aN`) even when that file is
  uncommitted. The log retains the original name and email but excludes source file contents.
  The CLI runs this Git command in the selected repository.

  ```
  git -c core.quotepath=off log --reverse --raw --encoding=UTF-8 --no-renames --no-show-signature --no-color --no-ext-diff --no-textconv \
    --pretty=format:"user:%aN%n%ct%nm1:%an%x1f%ae%x1f%cn%x1f%ce%x1f%(trailers:key=Co-authored-by,key=Made-with,unfold,separator=%x1f)%x1e%s"
  ```

- **Where:** nowhere. The history stays in memory (or in the file you name with `--output`)
  and is served only to your browser:
  - The server listens on `127.0.0.1`, not on your network.
  - The history sits at a random path that changes on every run.
  - Requests addressed to any other host name are refused.
  - The page may connect to this server only (`connect-src 'self'`), and no other page may
    embed it (`frame-ancestors 'none'`).
  - The player opens the history by its own link (`#src=…`), a fragment no server ever sees.
  - The command sends nothing anywhere, and it has no dependencies. (`npx` can download
    the package from the npm registry if you allow an online install.)
  - The terminal names the hosted site, gource.online, as plain text. Nothing contacts it.

Emails and trailers are only used to recognise AI agents in the browser; they are not shown.

## Options

`gource-online [options] [repository]` accepts an absolute or relative checkout path
(including a subdirectory). For compatibility, omitting it uses the current directory.
Use that form only in a trusted checkout. Relative output paths resolve from the caller's
directory. Choose a new file in a private unsynced folder outside every repository.

```
--port <n>         Port on 127.0.0.1 (default: any free port)
--no-open          Print the link instead of opening the browser
--output <file>    Save the history to <file> and exit, to open it in the
                   Gource player later
-h, --help         Show this help
-v, --version      Show the version (only the version, for scripts)
```

`--help` also shows examples.

On a machine reached over SSH, forward the port it prints
(`ssh -L <port>:127.0.0.1:<port> <host>`) and open the link on your computer, or make a
file with `--output history.gitlog` and open that.

Needs Node.js 18.18 or later and git.

## What comes from Gource

The command itself is new. It runs the git command that Gource runs (`formats/git.cpp`), with a few
fields added for AI co-authors, and the page it opens is Gource ported to WebAssembly: the simulation,
the layout and the look are Gource's (`crates/README.md` in the source maps the port to the C++).

## Licence and source

GPL-3.0-or-later, like Gource; the licence is in `COPYING`. This package contains the
compiled page (`dist/`). Its source, and the command's, is at
https://github.com/joe-byounghern-kim/gource-online (`apps/cli/` for the command, `apps/player/`, `packages/viewer/` and
`crates/` for the page).
