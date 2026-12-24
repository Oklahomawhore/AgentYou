import test from 'node:test';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { access, mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';
import pages from '../web/app.js';
import dial from '../docs/demo/day.js';

const docs = new URL('../docs/', import.meta.url);
const run = promisify(execFile);
const journalHash = rows => createHash('sha256').update(rows.map(r => JSON.stringify(r) + '\n').join('')).digest('hex');

test('published files match the static generator and the recorded clock', async () => {
  const { wakes } = JSON.parse(await readFile(new URL('field-test.json', docs), 'utf8'));
  assert.ok(wakes.length);
  for (const [name, html] of Object.entries(pages)) {
    assert.equal(await readFile(new URL(name, docs), 'utf8'), html, 'Run node web/app.js');
    assert.doesNotMatch(html, /<(script|iframe|form|input|button)\b|\b(?:src|action)="https?:|undefined/i);
    if (name.endsWith('.html')) {
      const cover = name === 'index.html' ? 'cover-en.png' : 'cover-zh.png';
      assert.ok(html.includes(`property="og:image" content="https://oklahomawhore.github.io/AgentYou/demo/${cover}"`));
      const png = await readFile(new URL('demo/' + cover, docs));
      assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [1280, 640]);
      for (const w of wakes) assert.ok(html.includes(new Date(w.time).toISOString()));
    }
  }
});

test('the opening dial follows the real rest across UTC midnight', async () => {
  const { turns, following, clock } = JSON.parse(await readFile(new URL('pause.json', docs), 'utf8'));
  const [rest, wake] = following;
  const elapsed = (Date.parse(wake.utc) - Date.parse(rest.utc)) / 1000;
  assert.equal(clock, 'system');
  assert.equal(rest.attention, 'rest');
  assert.equal(wake.cause, 'day');
  assert.equal(rest.next_utc, wake.utc);
  assert.equal(elapsed, 286);
  assert.throws(() => dial(turns.at(-1), rest), /midnight/);
  const svg = pages['demo/dial.svg'];
  assert.equal(svg, dial(rest, wake));
  assert.ok(svg.includes(rest.utc) && svg.includes(wake.utc));
  assert.ok(svg.includes(`pathLength="3600" stroke-dasharray="${elapsed} 3600"`));
  for (const file of ['index.html', 'zh.html']) {
    const [opening, next] = pages[file].split('</section>');
    assert.ok(opening.includes(`datetime="${rest.utc}"`));
    assert.ok(opening.includes(rest.utc.slice(11, 19)));
    assert.ok(opening.includes(wake.utc.slice(11, 19)));
    assert.ok(opening.includes(String(elapsed)));
    assert.match(next, /<section id="pause"/);
    assert.ok(next.includes(turns[0].utc));
    assert.ok(pages[file].includes('id="accelerated"'));
  }
});

for (const file of ['first-eight.json', 'paired-read.json', 'field-test.json', 'no-web.json']) {
  test(`alarms, sources and outcomes in ${file}`, async () => {
    const report = JSON.parse(await readFile(new URL(file, docs), 'utf8'));
    const { wakes, observations } = report;
    assert.equal(report.clock, 'accelerated');
    assert.equal(report.origin, null);
    assert.equal(report.assigned_task, null);
    assert.equal(wakes.length, 8);
    assert.ok(Date.parse(report.started_at) < Date.parse(report.finished_at));
    assert.match(report.raw_journal_sha256, /^[a-f0-9]{64}$/);
    const results = { read: 'read', search: 'found', write: 'written', recall: 'recalled', rest: 'rested' };
    for (const [i, w] of wakes.entries()) {
      const at = Date.parse(w.time) / 1000;
      const prev = wakes[i - 1];
      const midnight = (Math.floor(at / 86400) + 1) * 86400;
      assert.equal(w.step, i + 1);
      assert.equal(w.cause, !prev ? 'birth' : prev.time.slice(0, 10) === w.time.slice(0, 10) ? 'due' : 'day');
      if (prev) assert.equal(at, prev.next_at);
      const failed = w.result === 'failed';
      if (failed) assert.ok(w.error);
      else assert.equal(w.result, results[w.action.kind]);
      assert.equal(w.next_at, Math.min(midnight, at + (failed ? 60 : w.minutes) * 60));
      if (w.result === 'read') {
        if (w.action.title) assert.equal(w.title, w.action.title);
        else assert.equal(w.page, w.action.page);
        const leads = observations.filter(o => o.step <= w.step).at(-1).pages;
        const known = [...leads, ...(prev?.matches || [])];
        assert.ok(known.some(p => p.page === w.page && p.title === w.title));
        assert.equal(w.source, `https://en.wikipedia.org/w/index.php?oldid=${w.revision}`);
        assert.match(w.excerpt_sha256, /^[a-f0-9]{64}$/);
      }
      if (w.result === 'written') {
        assert.ok(w.characters > 0);
        assert.equal([...w.work].length, w.characters);
        assert.equal(createHash('sha256').update(w.work).digest('hex'), w.text_sha256);
      }
    }
    if (!report.web) {
      assert.deepEqual(observations, []);
      assert.equal(wakes.filter(w => w.result === 'written').length, 6);
      assert.equal(wakes[2].action.step, 1);
      assert.equal(wakes[4].result, 'failed');
      assert.equal(wakes[4].rejected.next_length, report.replay.stored_next);
      assert.equal(wakes[6].action.revises, null);
    }
    for (const o of observations) {
      if (o.unavailable) continue;
      const day = wakes[o.step - 1].time.slice(0, 10).replaceAll('-', '/');
      assert.equal(o.source, `https://en.wikipedia.org/api/rest_v1/feed/featured/${day}`);
      assert.ok(o.pages.length > 0 && o.pages.length <= 6);
    }
  });
}

test('the recorded early wake preserves the page and distinguishes identical excerpts', async () => {
  const c = JSON.parse(await readFile(new URL('revision-check.json', docs), 'utf8'));
  const [a, b] = c.observations;
  assert.equal(c.clock, 'system');
  assert.equal(b.cause, 'revision');
  assert.ok(a.revision < b.revision);
  assert.ok(Date.parse(a.observed_at) < Date.parse(b.published_at));
  assert.ok(Date.parse(b.published_at) <= Date.parse(b.observed_at));
  assert.equal((Date.parse(c.scheduled_alarm) - Date.parse(b.observed_at)) / 1000, c.earlier_by_seconds);
  assert.ok(c.earlier_by_seconds > 0);
  assert.equal(a.excerpt_sha256, b.excerpt_sha256);
  assert.equal(c.comparison, `https://en.wikipedia.org/w/index.php?diff=${b.revision}&oldid=${a.revision}`);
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

test('two rests end at different intervals when the UTC day changes', async () => {
  const { turns, replay, following } = JSON.parse(await readFile(new URL('pause.json', docs), 'utf8'));
  const all = turns.concat(following);
  for (const file of ['index.html', 'zh.html']) {
    const html = pages[file];
    assert.ok(html.split('</section>')[0].includes('href="#pause"'));
    const section = html.split('<section id="pause"')[1].split('</section>')[0];
    const timeline = section.split('<details>')[0];
    assert.deepEqual([...timeline.matchAll(/<time datetime="([^"]+)"/g)].map(m => m[1]), all.map(t => t.utc));
    assert.equal(timeline.match(/class="pass"/g).length, all.filter(t => t.action === 'search').length);
    assert.equal(timeline.match(/colspan="2"/g).length, all.filter(t => t.outcome === 'failed').length);
    const [nap, midnight] = following;
    const rest = timeline.split(nap.utc)[1].split('</tr>')[0];
    assert.ok(rest.includes(midnight.elapsed_seconds + (file === 'index.html' ? ' s' : ' 秒')));
    assert.ok(rest.includes(file === 'index.html' ? 'No call' : '未调用'));
    assert.ok(timeline.split(midnight.utc)[1].split('</tr>')[0].includes(file === 'index.html' ? 'Search 5' : '第 5 次搜索'));
    const scores = section.split('<details>')[1].split('</details>')[0];
    for (const entry of [turns.at(-1), replay]) {
      for (const [key, score] of Object.entries(entry.scores)) {
        const value = score.toFixed(4);
        assert.ok(scores.includes(key === entry.attention ? `<strong>${value}</strong>` : `<td>${value}</td>`));
      }
    }
    for (const f of ['pause.json', 'pause.csv', 'midnight.csv', 'docs/PAUSE.md']) assert.ok(section.includes(f));
  }
});

test('the first article links three search results to the decisions that followed', async () => {
  const { start, opportunities, read, following_wake: later } =
    JSON.parse(await readFile(new URL('first-read.json', docs), 'utf8'));
  const { runs } = JSON.parse(await readFile(new URL('morning.json', docs), 'utf8'));
  const online = runs.fork.turns.at(-1);
  const local = runs.fork.one_hour_later;
  const times = opportunities.flatMap(w => [w.result_utc, w.choice_utc]);
  assert.deepEqual(opportunities.map(w => [w.card_rank, w.result]), [[1, 'failed'], [1, 'found'], [1, 'read']]);
  assert.equal((Date.parse(times.at(-1)) - Date.parse(start)) / 1000, 95063);
  assert.equal(later.received_sha256, read.excerpt_sha256);
  times.push(opportunities.at(-1).result_utc, later.utc, online.at, local.at);
  assert.equal(later.local_phrase, runs.parent.one_hour_later.action.text);
  assert.equal(online.action.query.replace('between Serbia and', 'from Serbia to'), local.action.text);
  assert.equal(Date.parse(local.at) - Date.parse(online.at), 3600000);
  for (const run of Object.values(runs)) {
    assert.equal(run.one_hour_later.result, 'not_recalled');
    assert.equal(run.one_hour_later.minutes, 120);
  }
  assert.equal(later.result, 'not_recalled');
  assert.equal(later.local_phrase, later.previous_query.replace('transport ', 'transport links '));
  for (const file of ['index.html', 'zh.html']) {
    const html = pages[file];
    const day = html.split('<section id="first-day"')[1].split('</section>')[0];
    assert.ok(html.split('</section>')[0].includes('href="#first-day"'));
    assert.ok(day.includes('href="first-read.json"') && day.includes(`href="${read.source}"`));
    const stamps = [...day.matchAll(/<time datetime="([^"]+)">([^<]+)<\/time>/g)];
    assert.deepEqual(stamps.map(m => m.slice(1)), times.map(t => [t, t.slice(11, 16)]));
    const lines = [...day.matchAll(/<dd lang="en">(.+?)<\/dd>/g)];
    assert.deepEqual(lines.map(m => m[1]), [
      later.previous_query, later.local_phrase.replace(' links ', ' <mark>links</mark> '),
      online.action.query.replace('between', '<mark>between</mark>').replace(' and ', ' <mark>and</mark> '),
      local.action.text.replace('from', '<mark>from</mark>').replace(' to ', ' <mark>to</mark> ')
    ]);
    assert.ok(day.includes('docs/MORNING.md' + (file === 'zh.html' ? '' : '#english') + '"'));
    const anchor = file === 'zh.html' ? '从第二十步开始' : 'start-at-step-twenty';
    assert.ok(html.split('id="two-clocks"')[1].split('</section>')[0].includes('docs/TRY.md#' + anchor));
  }
});

test('both clocks show the inherited start, the extra wake and the shared alarm', async () => {
  const { start, sides } = JSON.parse(await readFile(new URL('forks.json', docs), 'utf8'));
  const { room } = JSON.parse(await readFile(new URL('missed-phrase.json', docs), 'utf8'));
  const [a, b, c, d, e, lookup] = sides.offline.turns;
  const [x, y, z, search] = sides.online.turns;
  assert.deepEqual([a.utc, x.utc, b.utc, y.utc], [start, start, a.alarm, a.alarm]);
  assert.equal(c.utc, b.alarm);
  assert.ok(c.utc < y.alarm);
  assert.equal(c.alarm, y.alarm);
  assert.deepEqual([d.utc, z.utc, z.result], [c.alarm, c.alarm, 'not_recalled']);
  assert.deepEqual([e.utc, search.utc, search.result], [d.alarm, z.alarm, 'found']);
  assert.equal(search.page_titles[0], 'Shadow');
  assert.deepEqual([lookup.utc, lookup.alarm, lookup.returned_step], [e.alarm, search.alarm, 4]);
  for (const file of ['index.html', 'zh.html']) {
    assert.match(pages[file], /<section class="opening">[\s\S]*?href="#two-clocks"/);
    const section = pages[file].split('<section id="two-clocks"')[1].split('</section>')[0];
    assert.ok(section.includes('href="forks.json"'));
    assert.ok(section.includes(search.page_titles[0]));
    assert.match(section, /aria-describedby="stop-rule"/);
    assert.match(section, /id="stop-rule">[^<]*(eight hours|八小时)/);
    assert.ok(pages[file].includes('<footer>') && pages[file].split('<footer>')[1].includes('href="https://github.com/Oklahomawhore/AgentYou"'));
    assert.match(section, /strongest at 5°|5 度时最明显/);
    assert.match(section, /Same phrase, same miss|又查了同一句，没找到/);
    assert.equal(sides.online.turns.at(-1).phrase, z.phrase);
    assert.equal(Date.parse(sides.online.turns[6].utc) - Date.parse(sides.online.turns[4].utc), 90 * 60 * 1000);
    const stopped = file === 'zh.html' ? '观察结束' : 'Run ended';
    const asleep = file === 'zh.html' ? '还没醒' : 'Still asleep';
    assert.ok(section.includes(`<td>${asleep}</td>`));
    const row = section.split(`datetime="${sides.offline.turns.at(-1).alarm}"`)[1].split('</tr>')[0];
    assert.ok(row.includes(`<td>${stopped}</td>`));
    const lines = [...section.matchAll(/<dd lang="en">([^<]+)<\/dd>/g)];
    assert.deepEqual(lines.map(m => m[1]), [search.query, search.next]);
    const fiction = [...section.matchAll(/<blockquote lang="en">([^<]+)<\/blockquote>/g)];
    assert.deepEqual(fiction.map(m => m[1]), [room[3].plan.action.text, x.fiction]);
    assert.match(section, /<td>[^<]*25[ °][^<]*<\/td><td>[^<]*4 [^<]*<\/td>/);
    const stamps = [...section.matchAll(/<time datetime="([^"]+)">([^<]+)<\/time>/g)];
    const times = [...new Set(Object.values(sides).flatMap(side => side.turns.map(t => t.utc)))].sort();
    assert.deepEqual(stamps.map(m => m.slice(1)), times.map(t => [t, t.slice(11, 19)]));
    assert.match(section, /<td>[^<]*10[ °][^<]*<\/td><td>[^<]*5[ °][^<]*<\/td>/);
  }
});

test('two real clocks diverge after one inherited search, then meet at midnight', async () => {
  const { clock, original, fork, earlier_build } = JSON.parse(await readFile(new URL('overnight.json', docs), 'utf8'));
  assert.equal(clock, 'system');
  assert.equal(fork.inherited, 1);
  assert.equal(fork.first_entry_sha256, original.first_entry_sha256);
  assert.deepEqual(fork.wakes[0], original.wakes[0]);
  assert.equal(fork.wakes[1].cause, 'fork');
  assert.notEqual(fork.wakes[1].action, original.wakes[1].action);
  for (const { wakes } of [original, fork, earlier_build]) {
    for (const [i, w] of wakes.entries()) {
      const at = Date.parse(w.time) / 1000;
      assert.equal(w.step, i + 1);
      if (i && w.cause !== 'fork') assert.equal(at, wakes[i - 1].next_at);
      const delay = w.result === 'failed' ? 60 : w.minutes;
      assert.equal(w.next_at, Math.min(at + delay * 60, (Math.floor(at / 86400) + 1) * 86400));
    }
    assert.equal(wakes.at(-1).cause, 'day');
    assert.equal(wakes.at(-1).time, '2026-12-20T00:00:00Z');
  }
  assert.deepEqual(original.wakes.slice(-3).map(w => w.pages), [[], [], []]);
  assert.equal(fork.wakes[5].error, 'request timed out');
  for (const key of ['query_sha256', 'results_sha256']) {
    assert.match(fork.wakes.at(-1)[key], /^[a-f0-9]{64}$/);
    assert.equal(fork.wakes.at(-1)[key], fork.wakes.at(-2)[key]);
  }
});

test('the resumed journals distinguish an old title from a phrase match', async () => {
  const { original, fork, resumed } = JSON.parse(await readFile(new URL('overnight.json', docs), 'utf8'));
  for (const [name, snapshot] of Object.entries({ original, fork })) {
    let last = snapshot.wakes.at(-1);
    for (const w of resumed[name]) {
      assert.equal(w.step, last.step + 1);
      const at = Date.parse(w.time) / 1000;
      assert.equal(w.late_by_seconds, at - last.next_at);
      assert.equal(w.next_at, at + 60 * w.minutes);
      if (w.action === 'search') {
        assert.equal(w.same_results_as, last.step);
        assert.equal(w.results_sha256, last.results_sha256);
      }
      last = w;
    }
    assert.equal(last.action, 'find');
    assert.equal(last.result, 'not_recalled');
    const input = resumed.request_check.observations.find(o => o.history === name);
    assert.equal(input.through_step, last.step);
    assert.equal(input.last_receipt, last.result);
    assert.equal(input.candidate_find_visible, name === 'fork');
    const source = input.candidate_earlier_read;
    if (name === 'fork') assert.equal(fork.wakes[source.step - 1].revision, source.revision);
    else assert.equal(source, null);
    for (const file of ['index.html', 'zh.html']) {
      const section = pages[file].split('<section id="fork"')[1].split('</section>')[0];
      assert.ok(section.includes(last.time) && section.includes('href="overnight.json"'));
    }
  }
  assert.equal(resumed.original[0].phrase_sha256, original.wakes[3].query_sha256);
  assert.equal(resumed.fork[2].phrase_sha256, resumed.fork[1].query_sha256);
  assert.equal(resumed.replay.pairs.length, 6);
  for (const pair of resumed.replay.pairs) {
    assert.ok(!resumed.replay.earlier_development_seeds.includes(pair.seed));
  }
});

test('the phrase experiment separates scripted history, blank starts and repeated searches', async () => {
  const data = JSON.parse(await readFile(new URL('recall-check.json', docs), 'utf8'));
  const { paired_test: paired, empty_start: blank, unassigned_web_run: web } = data;
  for (const trial of [paired, blank]) {
    for (const seed of paired.seeds) {
      const pair = trial.wakes.filter(w => w.seed === seed);
      assert.deepEqual(pair.map(w => w.version).sort(), ['candidate', 'published']);
    }
  }
  const hits = paired.wakes.filter(w => w.retrieved === 3);
  assert.equal(hits.length, 3);
  assert.ok(hits.every(w => w.action === 'find' && w.text === '白瓷碗' && paired.step_3.text.includes(w.text)));
  assert.equal(paired.wakes.at(-1).from_seed, hits[0].seed);
  assert.equal(paired.wakes.at(-1).result, 'failed');
  assert.deepEqual(blank.wakes.filter(w => w.result === 'written').map(w => [...w.text].length), [36, 47, 69, 54]);
  const queries = web.wakes.filter(w => w.action === 'search').map(w => w.query);
  assert.equal(queries.length, 6);
  assert.equal(new Set(queries).size, 1);
  assert.deepEqual(web.wakes.filter(w => w.same_results_as).map(w => w.same_results_as), [1, 6]);
});

test('the public sample preserves the first seven steps and leaves the eighth open', async () => {
  const data = JSON.parse(await readFile(new URL('lookup-history.json', docs), 'utf8'));
  const { run, comparison, sample_check: check } = data;
  assert.equal(journalHash(run.turns), run.jsonl_sha256);
  assert.equal(journalHash(run.turns.slice(0, 7)), check.first_seven_jsonl_sha256);
  assert.deepEqual(comparison.inherited_steps, [1, 2, 3, 4, 5, 6, 7]);
  assert.equal(check.turns.length, 2);
  for (const t of check.turns) {
    assert.equal(t.step, 8);
    assert.equal(t.cause, 'fork');
    assert.equal(t.outcome.kind, 'not_recalled');
    assert.equal(t.next_at - t.at, 1800);
  }
  const trials = comparison.pairs;
  assert.equal(trials.length, 6);
  assert.ok(trials.every(p => p.baseline.outcome.kind === 'not_recalled'));
  const drafts = trials.filter(p => p.candidate.outcome.kind === 'written').map(p => p.candidate.action);
  assert.equal(new Set(drafts.map(d => d.text)).size, 3);
  assert.equal(new Set(drafts.map(d => d.title)).size, 1);
  for (const file of ['index.html', 'zh.html']) {
    const section = pages[file].split('<section class="observation" id="seven">')[1].split('</section>')[0];
    assert.equal(section.match(/<details>/g).length, 5);
    for (const work of [run.turns[0].plan.action, run.turns[1].plan.action, ...drafts]) {
      assert.ok(section.includes(work.text));
    }
  }
});

test('two forks return to their own journals at their chosen times', async () => {
  const { run, sample_check: sample } = JSON.parse(await readFile(new URL('lookup-history.json', docs), 'utf8'));
  assert.equal(sample.next_wakes.length, sample.turns.length);
  for (const [i, wake] of sample.next_wakes.entries()) {
    const earlier = sample.turns[i];
    assert.equal(wake.step, earlier.step + 1);
    assert.equal(wake.cause, 'due');
    assert.equal(wake.at, earlier.next_at);
    assert.equal(wake.at, Date.parse(wake.time) / 1000);
    assert.equal(wake.next_at - wake.at, wake.plan.minutes * 60);
    assert.equal(wake.plan.action.kind, 'find');
    assert.equal(wake.plan.action.text === earlier.plan.action.text, i === 1);
    assert.equal(wake.outcome.kind, 'not_recalled');
    for (const turn of run.turns.slice(0, 2)) {
      const { title, text } = turn.plan.action;
      for (const source of [title, text]) {
        assert.ok(!source.toLowerCase().includes(wake.plan.action.text.toLowerCase()));
      }
    }
  }
  assert.deepEqual(sample.next_wakes.map(w => w.plan.minutes), [30, 45]);
});

test('second turns follow the note even when a lookup for its words misses', async () => {
  const { starts, note_test: notes, body_test: bodies } =
    JSON.parse(await readFile(new URL('own-notes.json', docs), 'utf8'));
  assert.equal(notes.rows.length, 40);
  assert.equal(bodies.rows.length, 28);
  assert.ok(notes.planned < starts.B.turns[1].time && bodies.planned < notes.planned);
  const note = key => starts[key].turns[0].plan.next;
  assert.notEqual(note('A'), note('B'));
  for (const name of ['index.html', 'zh.html']) {
    assert.ok(pages[name].includes(note('A') + '<br>' + note('B')));
    assert.ok(pages[name].includes('/docs/NEXT.md'));
  }
  let misses = 0, identical = 0, reversals = 0;
  for (const [key, other] of [['A', 'B'], ['B', 'A']]) {
    const { turns, original_row_sha256: hashes } = starts[key];
    assert.deepEqual(turns.map(t => createHash('sha256').update(JSON.stringify(t)).digest('hex')), hashes);
    assert.equal(turns[0].next_at, turns[1].at);
    assert.equal(turns[1].plan.aim, note(key));
    for (const series of [notes, bodies]) {
      assert.equal(new Set(series.seeds).size, 6);
      for (const seed of series.seeds) {
        const rows = series.rows.filter(r => r.seed === seed && r.history === key);
        const conditions = series === notes ? ['omit', 'other', 'own'] : ['A', 'B'];
        if (series.controls.includes(seed)) conditions.push('repeat');
        assert.deepEqual(rows.map(r => r.condition).sort(), conditions);
        const get = name => rows.find(r => r.condition === name);
        if (series === notes) {
          assert.equal(get('own').aim, note(key));
          assert.equal(get('other').aim, note(other));
          assert.ok(![note(key), note(other)].includes(get('omit').aim));
          if (get('repeat')) {
            assert.equal(get('repeat').aim, note(key));
            if (get('repeat').response_sha256 === get('own').response_sha256) identical++;
          }
        } else if (['A', 'B'].every(id => Object.keys(get(id).exclusive_phrases).join() === id)) {
          reversals++;
        }
        for (const row of rows) {
          if (row.action === 'write') {
            assert.equal(row.result.kind, 'written');
            continue;
          }
          assert.equal(row.action, 'find');
          const story = starts[series === notes ? key : row.condition].turns[0].plan.action;
          const hit = [story.text, turns[0].plan.action.title].some(s => s.toLowerCase().includes(row.phrase.toLowerCase()));
          assert.deepEqual(row.result, hit ? { kind: 'recalled', step: 1 } : { kind: 'not_recalled' });
          if (series === notes) {
            assert.equal(key, 'B');
            assert.equal(row.condition, 'other');
            assert.equal(hit, false);
            misses++;
          }
        }
      }
    }
  }
  assert.deepEqual([misses, identical, reversals], [3, 1, 0]);
});

test('a lookup can recover a work, revisit another lookup or miss again', async () => {
  const read = async file => JSON.parse(await readFile(new URL(file, docs), 'utf8'));
  const { room, source_sha256: hashes, single, series } = await read('missed-phrase.json');
  const { run, sample_check: sample } = await read('lookup-history.json');
  const { trials } = await read('two-models.json');
  const seven = run.turns.slice(0, 7);
  const history = {
    room9: room.slice(0, 8), room14: room.slice(0, 13), room18: room.slice(0, 17),
    breath10: seven.concat(sample.turns[1], sample.next_wakes[1]),
    breath11: seven.concat(trials[1].turns.map(t => t.record)),
  };
  assert.equal(room.length, 19);
  assert.ok(room.slice(5).every(t => t.outcome.kind === 'not_recalled' &&
    t.plan.action.text === room[5].plan.action.text));
  assert.equal(single.rows.length, 40);
  assert.equal(series.rows.length, 40);
  const totals = {};
  for (const [name, prefix] of Object.entries(history)) {
    assert.equal(journalHash(prefix), hashes[name]);
    const phrase = prefix.at(-1).plan.action.text;
    for (const arm of ['before', 'after']) {
      const select = r => r.case === name && r.arm === arm;
      const rows = single.rows.filter(select);
      assert.deepEqual(rows.map(r => r.seed), single.seeds);
      for (const row of rows) {
        const kind = row.result.kind;
        const source = kind === 'recalled' && prefix[row.result.step - 1].outcome.kind;
        const label = source ? (source === 'written' ? 'work' : 'other') :
          (kind === 'not_recalled' && row.action.text === phrase ? 'repeat' : kind);
        const key = arm + '/' + label;
        totals[key] = (totals[key] || 0) + 1;
      }
      const trail = series.rows.filter(select);
      assert.equal(trail.length, 4);
      let due = prefix.at(-1).next_at;
      for (const [i, turn] of trail.entries()) {
        assert.equal(turn.step, prefix.length + 1 + i);
        assert.equal(turn.at, due);
        due = turn.next_at;
      }
    }
  }
  assert.deepEqual(totals, { 'before/repeat': 20, 'after/work': 7, 'after/other': 2,
    'after/written': 4, 'after/repeat': 3, 'after/not_recalled': 4 });
});

test('six forks of the same seven steps returned on their own clocks', async () => {
  const data = JSON.parse(await readFile(new URL('two-models.json', docs), 'utf8'));
  const sample = JSON.parse(await readFile(new URL('lookup-history.json', docs), 'utf8'));
  const prefix = sample.run.turns.slice(0, 7);
  assert.equal(data.first_seven_jsonl_sha256, journalHash(prefix));
  assert.deepEqual([data.complete, data.web, data.jev, data.fixed_seed], [true, false, false, false]);
  assert.deepEqual(data.trials.map(t => `${t.model}/${t.trial}`), ['q3/1', 'q3/2', 'q3/3', 'sm3/1', 'sm3/2', 'sm3/3']);
  for (const { model, trial, turns } of data.trials) {
    const first = turns[0].record;
    assert.equal(first.cause, 'fork');
    if (model === 'q3') {
      assert.deepEqual(first.plan.action, { kind: 'find', text: 'the hum in the silence' });
      assert.equal(first.outcome.kind, 'not_recalled');
    } else {
      assert.deepEqual(first.outcome, { kind: 'recalled', step: [3, 7, 1][trial - 1] });
    }
    assert.deepEqual(turns.map(t => t.record.step), [8, 9, 10]);
    let prior = prefix.at(-1);
    for (const { record, jsonl_sha256, alarm_offset_seconds, recalled_in_input } of turns) {
      assert.equal(journalHash([record]), jsonl_sha256);
      assert.equal(Date.parse(record.time), record.at * 1000);
      assert.equal(recalled_in_input, prior.outcome.kind === 'recalled' ? prior.outcome.step : undefined);
      const delay = record.outcome.kind === 'failed' ? 3600 : record.plan.minutes * 60;
      const midnight = (Math.floor(record.at / 86400) + 1) * 86400;
      assert.equal(record.next_at, Math.min(record.at + delay, midnight));
      if (record.step > 8) {
        assert.equal(record.at - prior.next_at, alarm_offset_seconds);
        const delayed = model === 'sm3' && trial === 1 && record.step === 10;
        assert.equal(alarm_offset_seconds, delayed ? 48138 : 0);
        assert.equal(record.cause, prior.time.slice(0, 10) === record.time.slice(0, 10) ? 'due' : 'day');
      }
      prior = record;
    }
  }
  const rejected = data.trials[5].turns[1];
  assert.deepEqual(rejected.rejected_action, { kind: 'recall', step: 1, revises: null });
  assert.equal(rejected.record.outcome.kind, 'failed');
});

test('a repeated request can produce a different decision', async () => {
  const { comparison, recheck } = JSON.parse(await readFile(new URL('lookup-history.json', docs), 'utf8'));
  assert.equal(recheck.model_time_utc, comparison.observation_utc);
  const seeds = pairs => pairs.map(p => p.seed);
  assert.deepEqual(seeds(recheck.pairs), seeds(comparison.pairs));
  for (const pair of recheck.pairs) {
    for (const digest of [pair.earlier_request_sha256, pair.release_request_sha256]) {
      assert.match(digest, /^[\da-f]{64}$/);
    }
    assert.notEqual(pair.earlier_request_sha256, pair.release_request_sha256);
  }
  const counts = turns => ['written', 'recalled', 'not_recalled'].map(
    kind => turns.filter(t => t.outcome.kind === kind).length);
  assert.deepEqual(counts(comparison.pairs.map(p => p.candidate)), [3, 0, 3]);
  assert.deepEqual(counts(recheck.pairs.map(p => p.earlier_rerun)), [2, 0, 4]);
  assert.deepEqual(counts(recheck.pairs.map(p => p.release_run)), [1, 1, 4]);
});

test('step 14 returns to step 11 after a lookup and a different list', async () => {
  const report = JSON.parse(await readFile(new URL('overnight.json', docs), 'utf8'));
  const later = report.after_a_day;
  for (const name of ['original', 'fork']) {
    const records = [...report[name].wakes, ...report.resumed[name], ...later[name]];
    const last = records.at(-1);
    assert.ok(Date.parse(last.time) - Date.parse(records[0].time) > 86400000);
    for (const w of later[name]) {
      assert.equal(w.cause, 'due');
      assert.equal(Date.parse(w.time) / 1000, records[w.step - 2].next_at);
      assert.equal(w.next_at, Date.parse(w.time) / 1000 + 60 * w.minutes);
    }
    for (const file of ['index.html', 'zh.html']) {
      assert.ok(pages[file].split('id="fork"')[1].split('</section>')[0].includes(last.time));
    }
  }
  const fork = [...report.fork.wakes, ...report.resumed.fork, ...later.fork];
  assert.equal(fork.at(-1).step, 14);
  const matches = fork.slice(0, -1).filter(w => w.results_sha256 === fork.at(-1).results_sha256);
  assert.deepEqual(matches.map(w => w.step), [8, 9, 10, 11]);
  assert.deepEqual(later.comparison.identical_lists_at, matches.map(w => w.step));
  for (const obs of later.comparison.observations) {
    const updated = obs.version === 'candidate';
    assert.equal(obs.repeated_search, updated);
    assert.equal(obs.prior_result, updated ? matches.at(-1).step : null);
    assert.equal(obs.earlier_read, updated ? fork.find(w => w.result === 'read').step : null);
  }
  const trials = later.paired.turns;
  assert.equal(trials.length, 8);
  assert.equal(trials.filter(w => w.result === 'found').length, 3);
  assert.equal(trials.filter(w => w.result === 'not_recalled').length, 5);
});

test('first-wake replies cover all three labels for each clock and seed', async () => {
  const data = JSON.parse(await readFile(new URL('first-wake.json', docs), 'utf8'));
  const hash = s => createHash('sha256').update(s).digest('hex');
  for (const { record, jsonl_sha256 } of [...data.linux.rows, ...data.linux.recheck]) {
    assert.equal(hash(JSON.stringify(record) + '\n'), jsonl_sha256);
    assert.equal(record.at, Date.parse(record.time) / 1000);
    if (record.outcome.kind === 'failed') assert.equal(record.plan, null);
    const minutes = record.outcome.kind === 'failed' ? 60 : record.plan.minutes;
    assert.equal(record.next_at, record.at + 60 * minutes);
  }
  assert.deepEqual(data.linux.rows.map(r => [r.record.cause, r.record.outcome.kind]),
    [['birth', 'written'], ['fork', 'not_recalled']]);
  assert.deepEqual(data.linux.recheck.map(r => r.record.outcome.kind), ['written', 'failed']);
  const tags = ['birth', 'start', 'omit'];
  const totals = [];
  for (const series of data.series) {
    assert.equal(series.runs.length, 36);
    const orders = new Map();
    for (let i = 0; i < series.runs.length; i += 3) {
      const block = series.runs.slice(i, i + 3);
      assert.equal(new Set(block.map(r => r.utc)).size, 1);
      assert.equal(new Set(block.map(r => r.seed)).size, 1);
      assert.deepEqual(block.map(r => r.condition).sort(), [...tags].sort());
      const order = block.map(r => r.condition).join('/');
      orders.set(order, (orders.get(order) || 0) + 1);
    }
    assert.equal(new Set(series.runs.map(r => r.seed)).size, 12);
    assert.deepEqual([...orders.values()], [2, 2, 2, 2, 2, 2]);
    for (const r of series.runs) {
      assert.equal(hash(r.message), r.message_sha256);
      if (r.outcome.kind !== 'failed') {
        assert.equal(r.finish, 'stop');
        const action = JSON.parse(r.message).action.kind;
        assert.equal(r.outcome.kind, { write: 'written', rest: 'rested' }[action]);
      }
    }
    const counts = predicate => tags.map(tag => series.runs.filter(r => r.condition === tag && predicate(r)).length);
    totals.push([counts(r => /birth/i.test(r.message)),
      counts(r => r.outcome.kind !== 'failed' && /first breath/i.test(JSON.parse(r.message).aim))]);
  }
  const follow = data.series[3];
  assert.equal(follow.phase, 'follow-up');
  assert.equal(new Set(follow.runs.map(r => r.utc)).size, 4);
  const first = data.series[1].runs;
  assert.ok(follow.runs.every(r => !first.some(s => s.utc === r.utc || s.seed === r.seed)));
  assert.deepEqual(totals, [[[11,0,0],[0,0,0]],[[0,0,0],[12,0,0]],[[11,0,0],[0,0,0]],[[0,0,0],[10,0,0]]]);
});
