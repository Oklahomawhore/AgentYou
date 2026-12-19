// Render a 24-hour dial at build time. One ring per UTC date, earliest inside.
module.exports = function dial(wakes) {
  const dates = [...new Set(wakes.map(w => w.time.slice(0, 10)))];
  function xy(h, radius) {
    const angle = h * Math.PI / 12;
    return [Math.round(100 * Math.sin(angle) * radius) / 100,
            Math.round(-100 * Math.cos(angle) * radius) / 100];
  }
  function ring(i) {
    return 165 - (dates.length - 1 - i) * Math.min(26, 88 / dates.length);
  }
  const ticks = [], lines = [], labels = [], marks = [];
  for (let i = 0; i < 96; ++i) {
    const h = i / 4;
    ticks.push(`M${xy(h, i % 4 ? 184 : 178)}L${xy(h, 188)}`);
    if (!(i % 12)) {
      const [x, y] = xy(h, 211);
      labels.push(`<text x="${x}" y="${y + 5}">${String(h).padStart(2, '0')}</text>`);
      lines.push(`M${xy(h, 68)}L${xy(h, 174)}`);
    }
  }
  for (const w of wakes) {
    const d = new Date(w.time);
    const [x, y] = xy(d.getUTCHours() + d.getUTCMinutes() / 60 + d.getUTCSeconds() / 3600,
                      ring(dates.indexOf(w.time.slice(0, 10))));
    const miss = w.result === 'failed' ? ' fill="#143c40" stroke="#ff965f" stroke-width="3"' : '';
    marks.push(`<circle cx="${x}" cy="${y}" r="7.5"${miss}><title>${w.time}</title></circle>`);
  }
  const tracks = dates.map((_, i) => `<circle r="${ring(i)}"/>`);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-232 -232 464 464">
<circle r="191" fill="#143c40"/>
<g fill="none" stroke="#759592">
<path opacity=".38" d="${lines.join('')}"/>
${tracks.join('')}
<circle r="68"/><circle r="97" stroke-dasharray="1 6"/>
</g>
<path d="${ticks.join('')}" stroke="#e8e6d3" stroke-width="1.3"/>
<g fill="#294441" font-size="16" text-anchor="middle" font-family="monospace">${labels.join('')}</g>
<g fill="#ff965f" stroke="#143c40" stroke-width="2">${marks.join('')}</g>
<g fill="#f8f2db" text-anchor="middle">
<text font-family="Georgia,serif" font-size="50" y="8">24<tspan font-size="30" font-style="italic">h</tspan></text>
<text font-family="monospace" font-size="13" y="34" letter-spacing="3">UTC</text>
</g></svg>\n`;
};
