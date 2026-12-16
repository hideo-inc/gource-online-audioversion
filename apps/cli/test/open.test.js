// SPDX-License-Identifier: GPL-3.0-or-later
// @ts-check

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { makeRepo, tempDir } from './helpers.js';
import { outsideProject, resolveTool } from '../src/tools.js';
import { isRemoteShell, openCommand } from '../src/open.js';

const URL = 'http://127.0.0.1:5000/#src=%2Fabc%2Fa%2526b.gitlog&title=a%26b';

test('each platform opens the link as one argument, without a shell', () => {
  assert.deepEqual(openCommand(URL, 'darwin', {}), ['open', [URL]]);
  assert.deepEqual(openCommand(URL, 'win32', {}), ['rundll32', ['url.dll,FileProtocolHandler', URL]]);
  assert.deepEqual(openCommand(URL, 'linux', {}), ['xdg-open', [URL]]);
  assert.deepEqual(openCommand(URL, 'linux', { WSL_DISTRO_NAME: 'Ubuntu' }), [
    'rundll32.exe',
    ['url.dll,FileProtocolHandler', URL],
  ]);
  assert.equal(openCommand(URL, 'aix', {}), null);
});

test('Windows rejects relative, drive-relative, UNC, checkout and npm paths case-insensitively', () => {
  const root = 'C:\\Repo';
  for (const dir of ['.', 'C:bin', '\\bin', '\\\\other\\share', 'c:/repo/bin', 'D:/x/NODE_MODULES/.BIN']) {
    assert.equal(outsideProject(dir, root, 'win32'), false, dir);
  }
  assert.equal(outsideProject('C:\\RepoTools', root, 'win32'), true);
  assert.equal(outsideProject('D:\\Git\\cmd', root, 'win32'), true);
});

test('the browser opener gets a filtered PATH and an absolute executable outside the checkout', { skip: process.platform === 'win32' }, () => {
  const root = makeRepo();
  const local = join(root, 'bin');
  const safe = tempDir();
  mkdirSync(local);
  for (const dir of [local, safe]) writeFileSync(join(dir, 'open'), '', { mode: 0o755 });
  const path = process.env.PATH;
  try {
    process.env.PATH = local + ':.:';
    assert.equal(resolveTool('open', root), null);
    process.env.PATH += safe;
    const tool = resolveTool('open', root);
    assert.ok(tool);
    assert.equal(tool.env.PATH, tool.cwd);
    assert.equal(tool.file, join(tool.cwd, 'open'));
    assert.ok(!tool.env.PATH.includes(root));
  } finally {
    process.env.PATH = path;
  }
});

test('SSH sessions are recognised', () => {
  assert.equal(isRemoteShell({}), false);
  assert.equal(isRemoteShell({ SSH_TTY: '/dev/pts/1' }), true);
  assert.equal(isRemoteShell({ SSH_CONNECTION: '1 2 3 4' }), true);
});
