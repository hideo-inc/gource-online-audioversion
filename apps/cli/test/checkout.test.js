// SPDX-License-Identifier: GPL-3.0-or-later
// @ts-check

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, realpathSync, symlinkSync, writeFileSync } from 'node:fs';
import { delimiter, join, relative } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { version } from '../src/main.js';
import { makeRepo, tempDir } from './helpers.js';

const cli = fileURLToPath(new URL('../bin/gource-online.js', import.meta.url));
const posix = { skip: process.platform === 'win32' };

test('a relative checkout with spaces, from a neutral folder, keeps output relative to the caller', () => {
  const cwd = tempDir();
  const repo = makeRepo('my project');
  const run = spawnSync(process.execPath, [cli, '--port', '8080', relative(cwd, repo), '--no-open', '--output', 'saved'], { cwd, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  assert.ok(run.stdout.includes(realpathSync(repo)));
  assert.match(readFileSync(join(cwd, 'saved'), 'utf8'), /^user:Jane Doe/);
  assert.ok(!existsSync(join(repo, 'saved')));
});

test('missing folder fails before opening a browser or writing a file', () => {
  const cwd = tempDir();
  const run = spawnSync(process.execPath, [cli, '--output', 'saved', 'missing'], { cwd, encoding: 'utf8' });
  assert.equal(run.status, 1);
  assert.match(run.stderr, /missing.*directory/);
  assert.ok(!existsSync(join(cwd, 'saved')));
});

test('even a direct legacy invocation skips checkout git, PATH aliases, relative entries and npm bins', posix, () => {
  const repo = makeRepo();
  const cwd = join(repo, 'src');
  const outside = tempDir();
  const marker = join(outside, 'called');
  const local = join(repo, 'tools');
  const alias = join(outside, 'alias');
  const bin = join(outside, 'node_modules', '.bin');
  const link = join(outside, 'link');
  for (const dir of [local, cwd, bin]) {
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, 'git'), '#!/bin/sh\necho called > "$MARKER"\nexit 71\n', { mode: 0o755 });
  }
  symlinkSync(local, alias);
  mkdirSync(link);
  symlinkSync(join(local, 'git'), join(link, 'git'));
  const PATH = ['', '.', '../tools', local, alias, link, bin, process.env.PATH].join(delimiter);
  const env = { ...process.env, PATH, MARKER: marker, GIT_DIR: outside };
  const run = spawnSync(process.execPath, [cli, '--output', join(outside, 'saved')], { cwd, env, encoding: 'utf8' });
  assert.equal(existsSync(marker), false);
  assert.equal(run.status, 0, run.stderr);
  assert.match(readFileSync(join(outside, 'saved'), 'utf8'), /^user:Jane Doe/);
});

test('offline npx from a neutral folder ignores a checkout package of the same version and its npm settings', posix, () => {
  const cwd = tempDir();
  const repo = makeRepo('test project');
  const pkg = join(repo, 'node_modules', 'gource-online');
  const bin = join(repo, 'node_modules', '.bin');
  mkdirSync(pkg, { recursive: true });
  mkdirSync(bin);
  writeFileSync(join(repo, 'package.json'), '{"name":"demo"}');
  writeFileSync(join(repo, '.npmrc'), 'registry=https://invalid.invalid/\nscript-shell=missing-shell\n');
  writeFileSync(join(pkg, 'package.json'), JSON.stringify({ name: 'gource-online', version: version(), bin: { 'gource-online': 'cli' } }));
  writeFileSync(join(pkg, 'cli'), '#!/bin/sh\necho called > "$MARKER"\nexit 71\n', { mode: 0o755 });
  symlinkSync('../gource-online/cli', join(bin, 'gource-online'));
  const marker = join(cwd, 'called');
  const env = {
    PATH: process.env.PATH, HOME: cwd, MARKER: marker, npm_config_cache: join(cwd, 'cache'),
    npm_config_update_notifier: 'false', npm_config_userconfig: '/dev/null', npm_config_audit: 'false',
  };
  // Supply the package from disk so this test needs neither a registry nor a warm cache.
  const source = fileURLToPath(new URL('../', import.meta.url));
  const run = spawnSync('npx', ['--offline', '-y', '--ignore-scripts', '--package=' + source, 'gource-online',
    '--no-open', repo, '--output', 'saved'], { cwd, env, encoding: 'utf8', timeout: 15000 });
  assert.equal(existsSync(marker), false);
  assert.equal(run.status, 0, run.stderr);
  assert.match(readFileSync(join(cwd, 'saved'), 'utf8'), /^user:Jane Doe/);
});
