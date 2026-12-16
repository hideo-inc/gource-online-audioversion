// SPDX-License-Identifier: GPL-3.0-or-later
// @ts-check

// npm prepends project bins. Resolve the program ourselves and pass the
// filtered PATH to its children too. Never let Windows search the cwd.
import { accessSync, constants, existsSync, realpathSync, statSync } from 'node:fs';
import { delimiter, dirname, join, posix, win32 } from 'node:path';

/** Before rev-parse, exclude enclosing work trees too (the argument may be a subfolder).
 * @param {string} folder */
function boundary(folder) {
  let root = folder;
  for (let p = folder; ; p = dirname(p)) {
    if (existsSync(join(p, '.git'))) root = p;
    if (p === dirname(p)) return root;
  }
}

/** @param {string} file @param {string} root @param {NodeJS.Platform} [platform] */
export function outsideProject(file, root, platform = process.platform) {
  const windows = platform === 'win32';
  const path = windows ? win32 : posix;
  if (windows ? !/^[a-z]:[\\/]/i.test(file) : !path.isAbsolute(file)) return false;
  if (/(?:^|[\\/])node_modules[\\/]\.bin(?:[\\/]|$)/i.test(file)) return false;
  // Also cover case-insensitive macOS volumes.
  const rel = path.relative(root.toLowerCase(), file.toLowerCase());
  return path.isAbsolute(rel) || rel === '..' || rel.startsWith('..' + path.sep);
}

/** @param {string} name @param {string} folder */
export function resolveTool(name, folder) {
  let root;
  try {
    root = boundary(realpathSync(folder));
  } catch {
    return null;
  }
  const program = process.platform === 'win32' ? name + '.exe' : name;
  const dirs = new Set();
  let file;
  for (const entry of (process.env.PATH ?? '').split(delimiter)) {
    if (!outsideProject(entry, root)) continue;
    try {
      const dir = realpathSync(entry);
      if (!outsideProject(dir, root) || dir.includes(delimiter) || !statSync(dir).isDirectory()) continue;
      dirs.add(dir);
      if (file) continue;
      const target = realpathSync(join(dir, program));
      if (!outsideProject(target, root) || !statSync(target).isFile()) continue;
      accessSync(target, constants.X_OK);
      file = target;
    } catch {
      // Missing or inaccessible PATH entry or program.
    }
  }
  if (!file) return null;
  const env = { ...process.env };
  for (const key of Object.keys(env)) {
    if (/^(?:path$|git_|browser$)/i.test(key)) delete env[key];
  }
  env.PATH = [...dirs].join(delimiter);
  return { file, env, cwd: dirname(file) };
}
