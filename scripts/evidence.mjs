// Prints the evidence for each requirement: runs the tests of this project, and reads which tests show what
// from the table in `docs/specs/rules-management/evidence.md`.
//
// usage: node scripts/evidence.mjs
// exit:  0 every requirement is shown, 1 one is not, 3 the tests could not be run
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const SPECS = 'docs/specs/rules-management';
const CRATES = ['', '-custom', '-engine', '-mounts'].flatMap((end) => ['-p', `rules-management${end}`]);
const SPEED = 'commands::a_thousand_documents_take_less_than_a_second';

const read = (name) => readFileSync(`${SPECS}/${name}.md`, 'utf8');

// Runs Cargo, and gives the result of each test by its name.
function run(...options) {
  const { error, stdout, stderr } = spawnSync('cargo', ['test', ...options], {
    encoding: 'utf8',
    maxBuffer: 1 << 28,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  const found = [...(stdout ?? '').matchAll(/^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)/gm)];
  if (error || found.length === 0) {
    process.stderr.write(`Error: the tests could not be run\n${error?.message ?? stderr}\n  Fix: correct what Cargo reports\n`);
    process.exit(3);
  }
  return found.map(([, name, result]) => [name, result]);
}

const results = new Map(run(...CRATES, '--all-features', '--lib', '--bins', '--tests', '--no-fail-fast'));
// The speed counts only in a build for a release.
run('--release', '-p', 'rules-management', '--test', 'commands', '--', '--ignored', '--exact', SPEED)
  .forEach(([name, result]) => results.set(name, result));

const requirements = [...read('requirements').matchAll(/^- (\d+\.\d+) (.*(?:\n {2}.*)*)/gm)];
const rows = new Map([...read('evidence').matchAll(/^\| (\d+\.\d+) \| (.+) \|$/gm)]
  .map(([, id, tests]) => [id, [...tests.matchAll(/`([^`]+)`/g)].map(([, name]) => name)]));

const known = new Set(requirements.map(([, id]) => id));
const problems = [...rows.keys()].filter((id) => !known.has(id)).map((id) => `${id}: there is no such requirement`);
for (const [, id, text] of requirements) {
  const tests = rows.get(id) ?? [];
  const isShown = tests.length > 0 && tests.every((name) => results.get(name) === 'ok');
  process.stdout.write(`${isShown ? 'shown    ' : 'NOT SHOWN'} ${id} ${text.replace(/\s+/g, ' ')}\n`);
  tests.forEach((name) => process.stdout.write(`            ${results.get(name) ?? 'missing'}: ${name}\n`));
  if (!isShown) problems.push(`${id}: not shown`);
}
// A test that no row names still has to pass.
results.forEach((result, name) => result === 'FAILED' && problems.push(`${name}: failed`));
process.stdout.write(`\n${known.size} requirements, ${results.size} tests, ${problems.length} problems\n`);
problems.forEach((one) => process.stdout.write(`${one}\n`));
process.exit(problems.length === 0 ? 0 : 1);
