// SPDX-License-Identifier: GPL-3.0-or-later
// @ts-check

// One optional repository path. npm should start outside the checkout.

import { readFileSync } from 'node:fs';
import { parseArgs } from 'node:util';

export function version() {
  return String(JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8')).version);
}

/** Where the command's source can be read: the public repository (package.json `repository`). */
export const SOURCE = 'https://github.com/joe-byounghern-kim/gource-online';

/**
 * The help text. `bold` marks its headings (in a terminal; plain text elsewhere).
 * @param {(s: string) => string} [bold]
 */
export function usage(bold = (s) => s) {
  return `${bold('Usage:')} gource-online [options] [repository]

From a trusted neutral folder outside all projects, pass the checkout path.
Use a trusted PATH. npm can select local packages and settings before startup.
Omit the path only for a trusted current checkout. Serves on 127.0.0.1.
Nothing is uploaded.

${bold('Options:')}
  --port <n>         Port on 127.0.0.1 (default: any free port)
  --no-open          Print the link instead of opening the browser
  --output <file>    Save the history to <file> and exit, to open it in the
                     Gource player later
  -h, --help         Show this help
  -v, --version      Show the version

${bold('Examples:')}
  npx --offline -y gource-online@${version()} --no-open "/path/to/my repo"
  gource-online --port 8080 ../project
  gource-online --output history.gitlog ../project

Ask before any download. Relative output uses the caller's folder.

Source (GPL-3.0-or-later): ${SOURCE}
`;
}

export const USAGE = usage();

/**
 * @typedef {object} Options
 * @property {'run' | 'help' | 'version'} action
 * @property {number} port
 * @property {boolean} open
 * @property {string | null} output
 * @property {string} [repository]
 */

export class UsageError extends Error {
  /** @param {string} message */
  constructor(message) {
    super(message);
    this.name = 'UsageError';
  }
}

/**
 * @param {string[]} argv  arguments after the command name
 * @returns {Options}
 */
export function parseOptions(argv) {
  let parsed;
  try {
    parsed = parseArgs({
      args: argv,
      allowPositionals: true,
      strict: true,
      options: {
        port: { type: 'string' },
        'no-open': { type: 'boolean' },
        output: { type: 'string' },
        help: { type: 'boolean', short: 'h' },
        version: { type: 'boolean', short: 'v' },
      },
    });
  } catch (err) {
    throw new UsageError(parseError(err));
  }
  const { values, positionals } = parsed;
  if (values.help) return { action: 'help', port: 0, open: true, output: null };
  if (values.version) return { action: 'version', port: 0, open: true, output: null };
  if (positionals.length > 1 || positionals[0]?.trim() === '') {
    throw new UsageError('Pass at most one nonempty repository path.');
  }
  let port = 0;
  if (values.port !== undefined) {
    port = Number(values.port);
    if (!/^\d+$/.test(values.port) || port < 1 || port > 65535) {
      throw new UsageError(`--port must be a number from 1 to 65535, not "${values.port}".`);
    }
  }
  if (values.output !== undefined && values.output.trim() === '') {
    throw new UsageError('--output needs a file name, such as --output history.gitlog.');
  }
  return { action: 'run', port, open: !values['no-open'], output: values.output ?? null, ...(positionals.length ? { repository: positionals[0] } : {}) };
}

/**
 * Node's message for a mistake parseArgs found, in this command's words.
 * @param {unknown} err
 */
function parseError(err) {
  const message = err instanceof Error ? err.message : String(err);
  const code = /** @type {{ code?: string }} */ (err).code;
  const unknown = /^Unknown option '([^']+)'/.exec(message)?.[1];
  if (code === 'ERR_PARSE_ARGS_UNKNOWN_OPTION' && unknown) return `Unknown option "${unknown}".`;
  const option = /^Option '(?:-\w, )?(--[^' ]+)/.exec(message)?.[1];
  if (code === 'ERR_PARSE_ARGS_INVALID_OPTION_VALUE' && option) {
    if (/argument missing/.test(message)) {
      if (option === '--output') return '--output needs a file name, such as --output history.gitlog.';
      if (option === '--port') return '--port needs a number from 1 to 65535, such as --port 8080.';
      return `${option} needs a value.`;
    }
    if (/does not take an argument/.test(message)) return `${option} does not take a value.`;
  }
  return message;
}
