// SPDX-License-Identifier: GPL-3.0-or-later
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { needsTests } from './ci-changes.mjs';

const never = () => false;

test('documents nothing names skip CI', () => {
  assert.equal(needsTests(['docs/web-mvp/notes.md', 'CONTRIBUTING.md'], never), false);
});

test('a document code names, code, or an empty diff runs CI', () => {
  assert.equal(needsTests(['docs/README.md'], (file) => file === 'docs/README.md'), true);
  assert.equal(needsTests(['docs/a.md', 'crates/gource-core/src/lib.rs'], never), true);
  assert.equal(needsTests(['apps/cli/README.md'], never), true, 'Markdown inside a code directory is code');
  assert.equal(needsTests(['skills/gource-online/SKILL.md'], never), true);
  assert.equal(needsTests(['.github/workflows/ci.yml'], never), true);
  assert.equal(needsTests(['Cargo.toml'], never), true);
  assert.equal(needsTests([], never), true);
});
