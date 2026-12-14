// SPDX-License-Identifier: GPL-3.0-or-later

// The labels an agent follows to record a video. The hosted service's agent instructions (its SKILL.md, served at
// /llms.txt and copied into installed agent skills, which this release cannot update) name these controls by their
// text: "Record video", "Whole history", "Details", "Recipe in the file", "Length", "Custom length", "Custom speed",
// "Use browser download", "Record", "Confirm recording", "Start recording" and "Download video". Renaming one breaks
// every agent that has those instructions: change them together with the instructions, never alone.

import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { playing } from './mock-engine';

const LOG = '/samples/ai-coauthors.log';
/** The query the instructions give an agent, on the mock recorder. */
const AGENT = 'mock=1&mock-record=1&record=1&record-download=1&record-length=30&record-max-seconds=30&record-viewport=1280x720&record-framerate=30&record-tail-seconds=1&record-metadata=none';

test('the controls an agent\'s recording instructions name keep their labels', async ({ page }) => {
  await page.addInitScript(() => {
    window.__recordSink = async () => { throw new Error('Unexpected file picker'); };
  });
  await page.goto(playing(LOG, {}, AGENT));
  await expect(page.locator('.record-btn')).toHaveAccessibleName('Record video');
  const dialog = page.getByRole('dialog', { name: 'Record video' });
  await expect(dialog).toBeVisible({ timeout: 15_000 });

  await expect(dialog.getByRole('radio', { name: 'Whole history', exact: true })).toBeVisible();
  await expect(dialog.getByRole('radiogroup', { name: 'Length' }).or(dialog.getByRole('group', { name: 'Length', exact: true }))).toBeVisible();
  await expect(dialog.getByRole('radio', { name: 'Custom length', exact: true })).toBeVisible();
  await expect(dialog.getByRole('radio', { name: 'Custom speed', exact: true })).toBeVisible();
  await expect(dialog.getByLabel('Use browser download', { exact: true })).toBeChecked();
  const details = dialog.locator('summary', { hasText: /^Details$/ });
  await expect(details).toHaveCount(1);
  await details.click();
  // Its label wraps the select, whose chosen option then joins its accessible name.
  const metadata = dialog.locator('label.rec-inline', { has: page.locator('#rec-sel-metadata') });
  await expect(metadata.locator('span')).toHaveText('Recipe in the file');
  await expect(dialog.getByLabel(/^Recipe in the file/)).toBeVisible();
  // "Record" by its text, as the instructions say it.
  const record = dialog.locator('.rec-start');
  await expect(record).toHaveText('Record…');

  await record.click();
  const confirm = page.getByRole('dialog', { name: 'Confirm recording' });
  await expect(confirm).toBeVisible();
  await confirm.getByRole('button', { name: 'Start recording' }).click();
  await expect(page.getByRole('heading', { name: 'Video ready' })).toBeVisible({ timeout: 15_000 });
  // The test build saves nothing, so it shows no download link (cli-real.spec.ts clicks the real one); the screen still
  // points to it by name, and the link keeps the label.
  await expect(page.locator('.rec-local')).toContainText('choose Download video');
  expect(readFileSync(new URL('../src/record/dialog.ts', import.meta.url), 'utf8')).toContain(`download: name }, 'Download video')`);
});
