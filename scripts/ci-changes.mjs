// SPDX-License-Identifier: GPL-3.0-or-later
// Does this pull request change anything CI could check? Writes `code=true|false` to
// GITHUB_OUTPUT. Only `false` lets the CI jobs skip, and anything uncertain is `true`:
// a push, a diff git cannot give, or any file outside the narrow rule below.
//
// A file needs no CI when it is Markdown, or anything under docs/, outside the code
// directories, and its path is named nowhere outside docs/ and Markdown. Code that
// reads a document names it by its path, so a document code mentions, even in a
// comment or a test fixture, still gets the full run.
import { execFileSync } from 'node:child_process';
import { appendFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const CODE_DIRS = ['apps/', 'crates/', 'packages/', 'scripts/', 'src/', 'tests/', 'cmd/', 'fuzz/', 'deploy/',
  'data/', 'resources/', 'skills/', 'contrib/', 'dev/', 'infra/', 'm4/', '.github/'];

/** `mentioned(path)`: whether a file outside docs/ and Markdown names `path`. */
export function needsTests(files, mentioned) {
  if (files.length === 0) return true;
  return files.some((file) => {
    const document = file.startsWith('docs/') || file.endsWith('.md');
    if (!document || CODE_DIRS.some((dir) => file.startsWith(dir))) return true;
    return mentioned(file);
  });
}

function git(...args) {
  return execFileSync('git', args, { encoding: 'utf8' });
}

function mentionedInCode(file) {
  try {
    // The classifier and its test name documents themselves; they read none.
    git('grep', '--quiet', '--fixed-strings', file, '--', '.', ':(exclude)docs/**', ':(exclude)*.md', ':(exclude)scripts/ci-changes*.mjs');
    return true;
  } catch (error) {
    if (error.status === 1) return false; // git grep: no match
    return true;
  }
}

function decide() {
  if (process.env.GITHUB_EVENT_NAME !== 'pull_request') return true;
  let files;
  try {
    // The pull request checkout is its merge commit, fetched with its parents:
    // the first parent is the base branch. --no-renames lists a moved file under both
    // names, so moving a file code reads into docs/ still runs CI.
    files = git('diff', '--no-renames', '--name-only', 'HEAD^1', 'HEAD').split('\n').filter(Boolean);
  } catch {
    return true;
  }
  const code = needsTests(files, mentionedInCode);
  console.log(`${files.length} changed file(s); tests ${code ? 'run' : 'skipped'}`);
  if (!code) console.log(files.join('\n'));
  return code;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const code = decide();
  if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `code=${code}\n`);
  else console.log(`code=${code}`);
}
