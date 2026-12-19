// Build the read-only GitHub Pages archive. It never opens a runtime journal.
const fs = require('node:fs');
const path = require('node:path');
const notes = require('../docs/demo/replay.js');
const dial = require('../docs/demo/day.js');
const report = require('../docs/field-test.json');
const control = require('../docs/revision-check.json');
const repo = 'https://github.com/Oklahomawhore/AgentYou';
const site = 'https://oklahomawhore.github.io/AgentYou/';
const esc = value => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;')
  .replaceAll('>', '&gt;').replaceAll('"', '&quot;');

function archive(locale) {
  const c = notes[locale];
  const zh = locale === 'zh';
  const rows = report.wakes.map((w, i) => {
    const d = new Date(w.time).toISOString();
    const stamp = d.slice(5, 10) + '  ' + d.slice(11, 16);
    const detail = esc(c.details[i]);
    const content = w.result === 'read'
      ? `<a href="https://en.wikipedia.org/w/index.php?oldid=${Number(w.revision)}">${detail} ↗</a>`
      : w.result === 'failed' ? `<b>${detail}</b>` : `<span>${detail}</span>`;
    return `<li><time datetime="${d}">${stamp}</time>${content}</li>`;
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
<meta property="og:image:alt" content="${esc(c.caption)}">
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
      <p class="label">${c.label} &nbsp; / &nbsp; <time datetime="${report.date}">${report.date}</time></p>
      <h1>${c.title}</h1>
      <p class="intro">${c.intro}</p>
    </div>
    <figure>
      <img src="demo/dial.svg" width="464" height="464" alt="${c.records}">
      <figcaption>${c.caption}</figcaption>
    </figure>
  </section>
  <section class="observation">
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
</footer>
</body>
</html>\n`;
}

const pages = {
  'index.html': archive('en'), 'zh.html': archive('zh'),
  'demo/dial.svg': dial(report.wakes)
};
if (require.main === module) {
  for (const [name, html] of Object.entries(pages)) {
    fs.writeFileSync(path.join(__dirname, '../docs', name), html);
  }
}
module.exports = pages;
