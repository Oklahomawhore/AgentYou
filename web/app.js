// Build the read-only GitHub Pages archive. It never opens a runtime journal.
const fs = require('node:fs');
const path = require('node:path');
const notes = require('../docs/demo/replay.js');
const dial = require('../docs/demo/day.js');
const pauses = require('../docs/pause.json');
const report = require('../docs/field-test.json');
const control = require('../docs/revision-check.json');
const rail = require('../docs/first-read.json');
const morning = require('../docs/morning.json').runs.fork;
const twins = require('../docs/forks.json');
const room = require('../docs/missed-phrase.json').room;
const night = require('../docs/overnight.json');
const firstWake = require('../docs/first-wake.json');
const { starts } = require('../docs/own-notes.json');
const writing = require('../docs/lookup-history.json');
const repo = 'https://github.com/Oklahomawhore/AgentYou';
const site = 'https://oklahomawhore.github.io/AgentYou/';
const esc = value => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;')
  .replaceAll('>', '&gt;').replaceAll('"', '&quot;');

function comparison(c) {
  const { original: { wakes: a }, fork: { wakes: b }, resumed, after_a_day: later } = night;
  const stamp = w => `<time datetime="${esc(w.time)}">${esc(w.time.slice(5, 16).replace('T', ' '))}</time>`;
  const rows = [
    [a[1], b[1]], [a[2], b[3]], [a.at(-1), b.at(-1)],
    [resumed.original[0], resumed.fork[2]], [later.original[0], later.fork[1]]
  ];
  const lines = rows.map((pair, i) => {
    const cells = pair.map((w, j) => `<td>${stamp(w)}${esc(c.choices[i][j])}</td>`);
    const pause = i === 3 ? `<tr><td colspan="2">${esc(c.gap)}</td></tr>` : '';
    return `${pause}<tr>${cells.join('')}</tr>`;
  });
  return `<h3>${esc(c.shared)} <span>${stamp(a[0])} UTC</span></h3>
      <svg viewBox="0 0 400 32" width="400" height="32" aria-hidden="true">
        <path d="M200 0v5q0 9-10 9h-80q-10 0-10 10v4M200 5q0 9 10 9h80q10 0 10 10v4" fill="none" stroke="currentColor"/>
        <circle cx="100" cy="28" r="3"/><circle cx="300" cy="28" r="3"/>
      </svg>
      <table>
        <thead><tr><th scope="col">${esc(c.paths[0])}</th><th scope="col">${esc(c.paths[1])}</th></tr></thead>
        <tbody>${lines.join('\n')}</tbody>
      </table>`;
}

function piece(label, title, text) {
  return `<details>
          <summary><span>${esc(label)}</span> <i lang="en">${esc(title)}</i></summary>
          <blockquote lang="en">${esc(text)}</blockquote>
        </details>`;
}

function manuscripts(c) {
  const originals = writing.run.turns.slice(0, 2).map(w => w.plan.action);
  const drafts = writing.comparison.pairs
    .filter(p => p.candidate.outcome.kind === 'written')
    .map(p => p.candidate.action);
  function group(label, kind, texts) {
    const entries = texts.map((work, i) => piece(`${kind} ${i + 1}`, work.title, work.text));
    return `<h3>${esc(label)}</h3>\n        ${entries.join('\n        ')}`;
  }
  return `${group(c.originals, c.piece, originals)}
        ${group(c.continuations, c.draft, drafts)}`;
}

function firstObservations(c) {
  const tags = ['birth', 'start', 'omit'];
  const header = [c.model, 'birth', 'start', c.withheld]
    .map(name => `<th scope="col">${esc(name)}</th>`).join('');
  const rows = firstWake.series.map(series => {
    const follow = series.phase === 'follow-up';
    const answers = series.runs.filter(r => follow
      ? r.outcome.kind !== 'failed' && /first breath/i.test(JSON.parse(r.message).aim)
      : /birth/i.test(r.message));
    const cells = tags.map(tag => `<td>${answers.filter(r => r.condition === tag).length}</td>`);
    const name = follow ? c.recheck : series.model;
    return `<tr><th scope="row">${esc(name)}</th>${cells.join('')}</tr>`;
  });
  return `<h3>${esc(c.answerCount)}</h3>
      <table>
        <caption>${esc(c.firstCount)}</caption>
        <thead><tr>${header}</tr></thead>
        <tbody>${rows.slice(0, 3).join('\n')}</tbody>
        <tbody><tr><td colspan="4">${esc(c.secondCount)}</td></tr>${rows[3]}</tbody>
      </table>`;
}

function firstDay({ firstDay: c, split }, zh) {
  const { opportunities, read, following_wake: later } = rail;
  const stamp = time => `<time datetime="${esc(time)}">${esc(time.slice(11, 16))}</time>`;
  const rows = opportunities.map((w, i) => {
    const action = esc(c.actions[i]);
    const choice = w.result === 'read'
      ? `<a href="${esc(read.source)}">${action} ↗</a>` : action;
    return `<tr><td>${stamp(w.result_utc)}</td><td>${stamp(w.choice_utc)}</td><td>${choice}</td></tr>`;
  });
  const midnight = morning.turns.at(-1);
  const after = morning.one_hour_later;
  const marked = esc(later.local_phrase).replace(' links ', ' <mark>links</mark> ');
  return `<section id="first-day" class="observation">
    <div>
      <p class="label">${esc(split)}</p>
      <h2>${esc(c.title)}</h2>
      <p>${esc(c.interest)}</p>
      <p>${esc(c.day)}</p>
      <p>${esc(c.read)}</p>
      <a href="${repo}/blob/master/docs/DAY.md${zh ? '' : '#english'}">${esc(c.more)} ↗</a>
    </div>
    <div class="ledger branches">
      <h3 id="rail-title">${esc(c.page)} <span>${esc(opportunities[0].result_utc.slice(0, 10))} UTC</span></h3>
      <table aria-labelledby="rail-title">
        <thead><tr><th scope="col">${esc(c.seen)}</th><th scope="col">${esc(c.awake)}</th><th scope="col">${esc(c.action)}</th></tr></thead>
        <tbody>${rows.join('\n')}</tbody>
      </table>
      <details>
        <summary>${esc(c.later)}</summary>
        <dl>
          <dt>${stamp(opportunities.at(-1).result_utc)} · ${esc(c.public)}</dt>
          <dd lang="en">${esc(later.previous_query)}</dd>
          <dt>${stamp(later.utc)} · ${esc(c.local)}</dt>
          <dd lang="en">${marked}</dd>
        </dl>
        <p>${esc(c.missing)}</p>
      </details>
      <details id="morning">
        <summary>${esc(c.again)}</summary>
        <p>${esc(c.copied)}</p>
        <dl>
          <dt>${stamp(midnight.at)} UTC · ${esc(c.online)}</dt>
          <dd lang="en">${esc(midnight.action.query).replace('between Serbia and', '<mark>between</mark> Serbia <mark>and</mark>')}</dd>
          <dt>${stamp(after.at)} UTC · ${esc(c.offline)}</dt>
          <dd lang="en">${esc(after.action.text).replace('from Serbia to', '<mark>from</mark> Serbia <mark>to</mark>')}</dd>
        </dl>
        <p>${esc(c.laterAgain)}</p>
        <p>${esc(c.noon)}</p>
        <a href="${repo}/blob/master/docs/MORNING.md${zh ? '' : '#english'}">${esc(c.compareMorning)} ↗</a>
      </details>
      <a href="first-read.json">${esc(c.verify)} ↗</a>
    </div>
  </section>`;
}

function pause(c, zh) {
  const { turns, replay, following } = pauses;
  const clock = at => at.slice(11, 16);
  const wait = minutes => minutes < 60 ? `${minutes} ${c.mins}` : `${minutes / 60} ${c.hours}`;
  let n = 0;
  const rows = turns.concat(following).map(t => {
    const seconds = (Date.parse(t.next_utc) - Date.parse(t.utc)) / 1000;
    const delay = seconds % 60 ? `${seconds} ${c.seconds}` : wait(seconds / 60);
    let pair;
    if (t.outcome === 'failed') pair = `<td colspan="2">${c.low}</td>`;
    else if (t.attention === 'rest') pair = `<td><strong>${c.rest}</strong></td><td>${c.stopped}</td>`;
    else {
      n++;
      const action = zh ? `第 ${n} 次${c.search}` : `${c.search} ${n}`;
      pair = `<td class="pass">${c.change}</td><td>${action}</td>`;
    }
    return `<tr><th scope="row"><time datetime="${esc(t.utc)}">${clock(t.utc)}</time></th>${pair}<td>${delay}</td></tr>`;
  });
  const scores = (t, title, minutes) => {
    const cells = ['change', 'rest', 'continue'].map(key => {
      const score = t.scores[key].toFixed(4);
      return `<td>${key === t.attention ? `<strong>${score}</strong>` : score}</td>`;
    });
    return `<tr><th scope="row">${title} · ${wait(minutes)}</th>${cells.join('')}</tr>`;
  };
  return `<section id="pause" class="observation">
    <div>
      <p class="label">AgentYou ${esc(pauses.version)} · Jev-Style 0.8B + Qwen2.5 1.5B</p>
      <h2>${c.title}</h2>
      <p>${c.first}</p>
      <p>${c.second}</p>
      <p>${c.third}</p>
      <p>${c.midnight}</p>
      <a href="${repo}/blob/master/docs/PAUSE.md${zh ? '' : '#english'}">${c.how} ↗</a>
    </div>
    <div class="branches">
      <h3 id="pause-wakes">${c.heading} <span>${c.dates}</span></h3>
      <table aria-labelledby="pause-wakes">
        <thead><tr><th scope="col">UTC</th><th scope="col">Jev-Style</th><th scope="col">Qwen</th><th scope="col">${c.delay}</th></tr></thead>
        <tbody>${rows.join('\n')}</tbody>
      </table>
      <details>
        <summary id="five-minutes">${c.test}</summary>
        <p>${c.about}</p>
        <table aria-labelledby="five-minutes">
          <thead><tr><th scope="col">${c.delay}</th><th scope="col">${c.change}</th><th scope="col">${c.rest}</th><th scope="col">${c.again}</th></tr></thead>
          <tbody>${scores(turns.at(-1), c.live, turns.at(-2).minutes)}
${scores(replay, c.replay, replay.requested_minutes)}</tbody>
        </table>
        <a href="pause.csv">${c.scores} ↗</a>
      </details>
      <details>
        <summary>${c.links}</summary>
        <p>${c.alternate}</p>
        <a href="midnight.csv">${c.data} ↗</a>
      </details>
      <a href="pause.json">${c.results} ↗</a>
    </div>
  </section>`;
}

function archive(locale) {
  const c = notes[locale];
  const zh = locale === 'zh';
  const [rest, wake] = pauses.following;
  const interval = rest.utc.slice(11, 19) + ' – ' + wake.utc.slice(11, 19) + ' UTC';
  const rows = report.wakes.map((w, i) => {
    const d = new Date(w.time).toISOString();
    const stamp = d.slice(5, 10) + '  ' + d.slice(11, 16);
    const detail = esc(c.details[i]);
    const content = w.result === 'read'
      ? `<a href="https://en.wikipedia.org/w/index.php?oldid=${Number(w.revision)}">${detail} ↗</a>`
      : w.result === 'failed' ? `<b>${detail}</b>` : `<span>${detail}</span>`;
    return `<li><time datetime="${d}">${stamp}</time>${content}</li>`;
  });
  const original = room[3].plan.action;
  const [newDraft, , , search] = twins.sides.online.turns;
  const paths = ['offline', 'online'].map(side => {
    const { turns, stopped } = twins.sides[side];
    const choices = c.clock[side];
    if (turns.length !== choices.length) throw Error(`Missing ${side} clock entry`);
    const log = new Map(turns.map((turn, i) => [turn.utc, choices[i]]));
    return { log, last: turns.at(-1).utc, stopped };
  });
  const times = [...new Set(paths.flatMap(({ log }) => [...log.keys()]))].sort();
  const hour = times.map(time => {
    const cells = paths.map(({ log, last, stopped }) => {
      const idle = time > last && stopped === 'eight decisions' ? c.clock.over : c.clock.idle;
      return `<td>${esc(log.get(time) ?? idle)}</td>`;
    }).join('');
    return `<tr><th scope="row"><time datetime="${esc(time)}">${esc(time.slice(11, 19))}</time></th>${cells}</tr>`;
  });
  const title = esc(c.title.replace('<br>', zh ? '' : ' ')) + ' · AgentYou';
  return `<!doctype html>
<html lang="${zh ? 'zh-CN' : 'en'}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>${title}</title>
<meta name="description" content="${esc(c.intro)}">
<meta property="og:type" content="article">
<meta property="og:url" content="${site}${zh ? 'zh.html' : ''}">
<meta property="og:title" content="${title}">
<meta property="og:description" content="${esc(c.intro)}">
<meta property="og:image" content="${site}demo/cover-${locale}.png">
<meta property="og:image:width" content="1280">
<meta property="og:image:height" content="640">
<meta property="og:image:alt" content="${interval}. ${esc(c.caption)}">
<meta name="twitter:card" content="summary_large_image">
<link rel="canonical" href="${site}${zh ? 'zh.html' : ''}">
<link rel="alternate" hreflang="en" href="${site}">
<link rel="alternate" hreflang="zh-CN" href="${site}zh.html">
<link rel="icon" href="demo/icon.svg">
<link rel="stylesheet" href="demo/day.css">
</head>
<body>
<header>
  <div class="brand"><img src="demo/icon.svg" alt="" width="27" height="27">AgentYou</div>
  <nav><a lang="${zh ? 'en' : 'zh-CN'}" href="${c.other}">${c.lang}</a><a href="${repo}">GitHub <span aria-hidden="true">↗</span></a></nav>
</header>
<main>
  <section class="opening">
    <div>
      <p class="label">${c.label} <time datetime="${rest.utc}">${rest.utc.slice(0, 10)} UTC</time></p>
      <h1>${c.title}</h1>
      <p class="intro">${c.intro}</p>
      <div class="contents">
        <a href="#pause">${c.pause.link} <span aria-hidden="true">↓</span></a>
        <a href="#first-day">${c.followDay} <span aria-hidden="true">↓</span></a>
        <a href="#two-clocks">${c.followForks} <span aria-hidden="true">↓</span></a>
      </div>
    </div>
    <figure>
      <img src="demo/dial.svg" width="464" height="464" alt="${interval}">
      <figcaption>${c.caption}</figcaption>
    </figure>
  </section>
  ${pause(c.pause, zh)}
  <section class="observation" id="accelerated">
    <div>
      <p class="label">${c.method}</p>
      <h2>${c.section}</h2>
      <p>${c.finding}</p>
      <p>${c.limit}</p>
      <a href="${repo}/blob/master/docs/FIELD-TEST.md${zh ? '' : '#english'}">${c.notes} ↗</a>
    </div>
    <div class="ledger">
      <h3>${c.records} <span>UTC</span></h3>
      <ol>${rows.join('\n')}</ol>
      <a href="field-test.json">${c.data} ↗</a>
    </div>
  </section>
  ${firstDay(c, zh)}
  <section class="observation" id="first">
    <div>
      <p class="label">${c.cue}</p>
      <h2>${c.whoChose}</h2>
      <p>${c.linux}</p>
      <p>${c.words}</p>
      <p>${c.later}</p>
      <a href="${repo}/blob/master/docs/FIELD-TEST.md#${zh ? '这算谁出的题' : 'who-picked-the-subject'}">${c.notes} ↗</a>
    </div>
    <div class="ledger branches">
      ${firstObservations(c)}
      <a href="first-wake.json">${c.replyData} ↗</a>
      <article id="note">
        <h3>${c.twoNotes}</h3>
        <blockquote lang="en">${esc(starts.A.turns[0].plan.next)}<br>${esc(starts.B.turns[0].plan.next)}</blockquote>
        <p>${c.noteSwap}</p>
        <a href="${repo}/blob/master/docs/NEXT.md${zh ? '' : '#english'}">${c.inspectNotes} ↗</a>
      </article>
    </div>
  </section>
  <section id="fork" class="observation">
    <div>
      <p class="label">${c.split}</p>
      <h2>${c.splitTitle}</h2>
      <p>${c.origin}</p>
      <p>${c.reunion}</p>
      <p>${c.nextDay}</p>
    </div>
    <div class="ledger branches">
      ${comparison(c)}
      <a href="overnight.json">${c.pathsData} ↗</a>
    </div>
  </section>
  <section id="two-clocks" class="observation">
    <div>
      <p class="label">${c.split}</p>
      <h2>${c.withWiki}</h2>
      <p>${c.oneLamp}</p>
      <p>${c.twoAlarms}</p>
      <dl>
        <dt>${c.toWiki}</dt>
        <dd lang="en">${esc(search.query)}</dd>
        <dt>${c.toSelf}</dt>
        <dd lang="en">${esc(search.next)}</dd>
      </dl>
      <p>${c.materials}</p>
      <p>${c.threshold}</p>
      <a href="${repo}/blob/master/docs/FORKS.md${zh ? '' : '#english'}">${c.forkReport} ↗</a>
    </div>
    <div class="ledger branches">
      <h3 id="forkHour">${c.forkHour} <span>${twins.start.slice(0, 10)} UTC</span></h3>
      <table aria-labelledby="forkHour" aria-describedby="stop-rule">
        <thead><tr><th scope="col">${c.at}</th><th scope="col">${c.noWeb}</th><th scope="col">${c.wiki}</th></tr></thead>
        <tbody>${hour.join('\n')}</tbody>
      </table>
      <p id="stop-rule">${c.stopRule}</p>
      <h3 class="drafts">${c.sameTitle}</h3>
      <p>${c.findTitle}</p>
      ${piece(c.oldStep, original.title, original.text)}
      ${piece(c.newStep, newDraft.title, newDraft.fiction)}
      <a href="forks.json">${c.bothRecords} ↗</a>
      <a href="${repo}/blob/master/docs/TRY.md#${zh ? '从第二十步开始' : 'start-at-step-twenty'}">${esc(c.tryRoom)} ↗</a>
    </div>
  </section>
  <section class="observation" id="seven">
    <div>
      <p class="label">${c.sevenLabel}</p>
      <h2>${c.eighth}</h2>
      <p>${c.sevenPast}</p>
      <p>${c.sevenChoice}</p>
      <p>${c.sevenLimit}</p>
      <a href="${repo}/blob/master/docs/TRY.md#${zh ? '从第八步开始' : 'start-at-step-eight'}">${c.openSeven} ↗</a>
    </div>
    <div class="manuscripts">
        ${manuscripts(c)}
        <a href="lookup-history.json">${c.verifySeven} ↗</a>
        <h3>${c.moreForks}</h3>
        <p>${c.miss}</p>
        <a href="${repo}/blob/master/docs/FIELD-TEST.md#${zh ? '六个分身的第八到第十步' : 'six-forks-through-step-ten'}">${c.throughTen} ↗</a>
    </div>
  </section>
  <section class="observation control">
    <div>
      <p class="label">${c.preceding}</p>
      <h2>${c.compareTitle}</h2>
    </div>
    <div>
      <p>${c.earlier}</p>
      <p>${c.correction}</p>
      <a href="first-eight.json">${c.first} ↗</a>
      <a href="paired-read.json">${c.second} ↗</a>
      <a href="field-test.json">${c.result} ↗</a>
    </div>
  </section>
  <section class="observation control">
    <div>
      <p class="label">${c.offline}</p>
      <h2>${c.writing}</h2>
    </div>
    <div>
      <p>${c.text}</p>
      <p>${c.versions}</p>
      <a href="no-web.json">${c.works} ↗</a>
    </div>
  </section>
  <section class="observation control">
    <div>
      <p class="label">${c.control}</p>
      <h2>${c.change}</h2>
    </div>
    <div>
      <p>${c.article}</p>
      <p>${c.evidence}</p>
      <a href="revision-check.json">${c.check} ↗</a>
      <a href="${esc(control.comparison)}">${c.compare} ↗</a>
    </div>
  </section>
</main>
<footer>
  <span>${c.archive} · AgentYou</span>
  <a href="${repo}/blob/master/docs/REACTIVE.md#a-short-observation">${c.run} ↗</a>
  <a href="${repo}/tree/master/crates/yourself-server/src">${c.code} ↗</a>
  <a href="${repo}">${c.star} ↗</a>
</footer>
</body>
</html>\n`;
}

const pages = {
  'index.html': archive('en'), 'zh.html': archive('zh'),
  'demo/dial.svg': dial(...pauses.following)
};
if (require.main === module) {
  for (const [name, html] of Object.entries(pages)) {
    fs.writeFileSync(path.join(__dirname, '../docs', name), html);
  }
}
module.exports = pages;
