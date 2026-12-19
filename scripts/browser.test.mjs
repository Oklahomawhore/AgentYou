import test from 'node:test';
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { access, mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';
import pages from '../web/app.js';

const docs = new URL('../docs/', import.meta.url);
const run = promisify(execFile);

test('published files match the static generator and the recorded clock', async () => {
  const { wakes } = JSON.parse(await readFile(new URL('field-test.json', docs), 'utf8'));
  assert.ok(wakes.length);
  for (const [name, html] of Object.entries(pages)) {
    assert.equal(await readFile(new URL(name, docs), 'utf8'), html, 'Run node web/app.js');
    assert.doesNotMatch(html, /<(script|iframe|form|input|button)\b|\b(?:src|action)="https?:|undefined/i);
    for (const w of wakes) {
      const stamp = new Date(w.time).toISOString();
      assert.ok(html.includes(name.endsWith('.svg') ? w.time : stamp));
    }
  }
});

for (const [file, lang] of [['index.html', 'en'], ['zh.html', 'zh-CN']]) {
  test(`Chromium can read ${file} offline`, { timeout: 45000 }, async t => {
    const chrome = process.env.YOURSELF_CHROMIUM || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
    try { await access(chrome); }
    catch (error) {
      if (process.env.YOURSELF_CHROMIUM) throw error;
      t.skip('Set YOURSELF_CHROMIUM to run browser checks');
      return;
    }
    const profile = await mkdtemp(join(tmpdir(), 'agentyou-archive-'));
    try {
      const { stdout } = await run(chrome, [
        '--headless=new', '--no-first-run', '--no-default-browser-check',
        '--disable-background-networking', '--disable-extensions', '--disable-component-update',
        '--disable-sync', '--disable-gpu', '--dump-dom', `--user-data-dir=${profile}`,
        new URL(file, docs).href
      ], { timeout: 30000 });
      assert.ok(stdout.includes(`<html lang="${lang}">`));
      assert.match(stdout, /<main>[\s\S]*<h1>.+<\/h1>[\s\S]*<li><time datetime=/);
      assert.match(stdout, /href="field-test.json"/);
      assert.match(stdout, /src="demo\/dial.svg"/);
    } finally {
      await rm(profile, { recursive: true, force: true, maxRetries: 4 });
    }
  });
}
