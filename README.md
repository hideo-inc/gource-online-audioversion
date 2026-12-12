<div align="center">

# Gource Online

**Watch any git repository's history grow, right in your browser.**

Files branch out like a living tree, and every contributor flies in to the files they change,
commit by commit. It's [Gource](https://gource.io), the classic visualiser, now with nothing to install.

[**Try it on gource.online →**](https://gource.online) &nbsp;·&nbsp;
[Run it on your own repo](#your-own-repository-private-too) &nbsp;·&nbsp;
[Let your AI agent do it](#let-your-coding-agent-do-it)

[![npm](https://img.shields.io/npm/v/gource-online/beta?label=npx%20gource-online&color=4c9a2a)](https://www.npmjs.com/package/gource-online)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSING.md)
[![GitHub stars](https://img.shields.io/github/stars/joe-byounghern-kim/gource-online?style=social)](https://github.com/joe-byounghern-kim/gource-online/stargazers)

<!--
  HERO DEMO: put a 10–15 second clip here. It is the single most useful thing on this page.
  Easiest way: edit this file on github.com and drag an MP4 (under 10 MB) into the editor.
  GitHub turns it into a https://github.com/user-attachments/assets/... line that plays inline.
  Replace this whole comment with that line.
-->

</div>

> **Beta.** Things move fast. If something breaks, an [issue](https://github.com/joe-byounghern-kim/gource-online/issues) helps a lot.

## Why

I've used Gource almost every year of my ten or so years as a developer, to look back on a project
or show a team how far it came. Installing it was always a bit of a hassle, so I made a web version
that's easier to use. Same simulation, same look, drawn with WebGL2 in the browser.

## Try it in 10 seconds

### A public GitHub or GitLab repo

Paste the URL on [gource.online](https://gource.online), or open a link directly:

```
https://gource.online/github/<owner>/<repo>
https://gource.online/gitlab/<group>/<project>
```

Add `branch`, `since`, `until` (YYYY-MM-DD) or `path` to focus on part of it, for example
`https://gource.online/github/acaudwell/Gource?since=2015-01-01&path=src`.

### Your own repository (private too)

Inside any git checkout:

```bash
npx -y gource-online@beta
```

It reads the history with `git log`, serves it from `127.0.0.1` and opens the player.
**Nothing is uploaded.** It reads names, emails, dates, commit subjects, co-author trailers and file paths,
never file contents. Needs git and Node.js 18.18+.

### Just a log file

Drop a `git log` or Gource custom log onto [viewer.gource.online](https://viewer.gource.online).
It's read in your browser.

## What you get

- 🌳 **Gource, faithfully ported.** The same simulation, ported from the C++ to Rust and WebAssembly, and checked frame by frame against the original.
- 🎬 **Export an MP4** of your run: pick the size (vertical and square too), frame rate and length, down to 15 seconds.
  An optional title card opens it and a small end card closes it. Encoded on your machine.
- 🤖 **AI co-authors show up.** Commits made with a coding agent (a `Co-authored-by:` trailer, or an agent as the author)
  dress that contributor in a cape and shades in the agent's colour, so you can see where AI helped.
- 🎛️ **Tune it live:** speed, date range, filters by file or user, colours and style presets.
- 🔒 **Private stays private.** Local repos never leave your computer.
- 🧩 **Embed it** in your own page with the `<gource-viewer>` web component (`packages/viewer`, built from source for now).

## Let your coding agent do it

Install the [skill](skills/gource-online/SKILL.md), then ask your agent to *"show this repository in Gource Online"*,
or *"record this project with Gource Online and download the MP4"*:

```bash
npx skills add joe-byounghern-kim/gource-online
```

It picks the right route by itself (local command for a checkout, a link for a public repo).
Without the skill, an agent with a desktop browser can follow [gource.online/llms.txt](https://gource.online/llms.txt).

## Good for

- **Your year in commits:** a 30-second clip of everything you shipped.
- **Release posts and talks:** show the project growing instead of telling.
- **Onboarding:** let a new teammate see who works on what, and where the code lives.
- **Thanking contributors:** everyone who helped appears in the tree.

## Gource Online vs. installing Gource

| | Gource (desktop) | Gource Online |
|---|---|---|
| Install | Native build or package manager | None: a browser tab, or one `npx` command |
| Public repos | Clone first | Paste the URL |
| Private repos | Yes | Yes, read locally, nothing uploaded |
| Video export | Pipe frames to ffmpeg | MP4 button in the browser |
| Share a run | Send the video | Send a link with your settings |

Gource itself is excellent and still the right tool for many setups. This project keeps its
upstream code unchanged beside the port, and credits it everywhere.

## Limits (for now)

- The hosted site reads up to 150,000 commits of a repository. Above that it shows the most recent part;
  for all of it, use a date range, a folder, or the local `npx` command.
- MP4 export is tested in desktop Chrome and Edge (it needs WebGL2 and WebCodecs). Other browsers may work, but are untested.

## If it was useful

If Gource Online showed you something nice about your project, a ⭐ helps other developers find it.
Sharing a clip of your repo is even better. Questions and ideas are welcome as
[issues](https://github.com/joe-byounghern-kim/gource-online/issues).

## Contributing

Issues and pull requests are welcome. For larger changes, open an issue first.
Build and test steps, and the DCO sign-off, are in [`CONTRIBUTING.md`](CONTRIBUTING.md).

<details>
<summary><b>How the port is organised</b> (for contributors)</summary>

Gource is a C++ and OpenGL program. This repository is a fork of it: upstream's tree is kept
unchanged as the reference, and the port lives beside it.

| Path | What | Where it comes from |
|---|---|---|
| `src/`, `data/`, `cmd/`, `contrib/`, `dev/`, `resources/`, `tests/`, the autotools files, `README.gource.md` | Gource 0.57, C++ | Upstream at commit `70db547`, unchanged. `README.gource.md` is upstream's README. Added: `data/decorations.png` and `tests/fixtures/custom-log/` |
| `crates/gource-core` | The simulation | Ported from `gource.cpp`, `dirnode.cpp`, `file.cpp`, `user.cpp`, `action.cpp`, `zoomcamera.cpp`, `gource_settings.cpp` and parts of Core |
| `crates/gource-sources` | Log readers and the custom log writer | Ported from `formats/custom.cpp`, `formats/git.cpp`, `formats/commitlog.cpp` |
| `crates/gource-render` | Frame building and draw order | Ported from `gource.cpp` (`draw`, `updateVBOs`), `spline.cpp`, `key.cpp`, `textbox.cpp` |
| `crates/gource-render-webgl2` | The WebGL2 backend | Shaders rewritten from `data/shaders/`; Gource's sprites |
| `crates/gource-web` | The wasm module | New; drives `update` and `draw` as `Gource` does |
| `crates/gource-cli` | `gource-rs`: log conversion, headless runs | New; `convert` is `gource --output-custom-log` |
| `crates/gource-mux` | MP4 writer for the recorder | New |
| `packages/viewer` | `<gource-viewer>` | New; its option list follows `gource_settings.cpp` |
| `apps/player` | The player: playback, options, recording, AI statistics | New |
| `apps/cli` | `npx gource-online` | New; it runs Gource's own git command |
| `packages/protocol` | The shared contract (MIT) | New; it pins the git command of `formats/git.cpp` |

[`crates/README.md`](crates/README.md) and each crate's README map the port file by file to the C++
it follows. `docs/web-mvp/PARITY.md` records how closely the frames match.
The branch `master` is upstream Gource's history, untouched. This project's work is on `main`.

More: [architecture](docs/ARCHITECTURE.md) · [features beyond Gource](docs/features/) ·
[CI and security checks](docs/ci-readiness.md) · [security policy](SECURITY.md)

</details>

## Licence and credit

GPL-3.0-or-later, as Gource is, except `packages/protocol` and `skills/` (MIT). See [`LICENSING.md`](LICENSING.md).

Gource is © Andrew Caudwell and contributors, and this project would not exist without it.
[`THANKS`](THANKS) lists upstream's contributors. If you'd like to support the original author,
Gource has a [Ko-fi](https://ko-fi.com/acaudwell).
