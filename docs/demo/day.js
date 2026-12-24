// The last hour of the UTC day. The arc runs from the second rest to midnight.
module.exports = function dial(rest, wake) {
  const seconds = (Date.parse(wake.utc) - Date.parse(rest.utc)) / 1000;
  if (rest.attention !== 'rest' || rest.next_utc !== wake.utc || wake.cause !== 'day' ||
      !wake.utc.endsWith('T00:00:00Z') || !(seconds > 0 && seconds < 3600)) {
    throw new Error('Expected a rest ending at the next UTC midnight within an hour');
  }
  function xy(minute, r) {
    const angle = minute * Math.PI / 30;
    return [Math.round(100 * Math.sin(angle) * r) / 100,
            Math.round(-100 * Math.cos(angle) * r) / 100];
  }
  const ticks = [], labels = [];
  for (let m = 0; m < 60; m++) {
    ticks.push(`M${xy(m, m % 5 ? 180 : 170)}L${xy(m, 187)}`);
    if (m % 5 === 0) {
      const [x, y] = xy(m, 211);
      labels.push(`<text x="${x}" y="${y + 6}">${String(m).padStart(2, '0')}</text>`);
    }
  }
  const start = -seconds / 60;
  const [x, y] = xy(start, 153);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-232 -232 464 464">
<title>${rest.utc} – ${wake.utc}</title>
<circle r="191" fill="#143c40"/>
<g fill="none">
<circle r="153" stroke="#759592"/>
<circle r="119" stroke="#759592" stroke-dasharray="1 6"/>
<path d="${ticks.join('')}" stroke="#e8e6d3" stroke-width="2"/>
<circle r="153" pathLength="3600" stroke-dasharray="${seconds} 3600" transform="rotate(-90) scale(1 -1)" stroke="#ff965f" stroke-width="10"/>
<path d="M${xy(start, 91)}L${xy(start, 188)}" stroke="#ff965f" stroke-width="3"/>
<path d="M0 -125V-190" stroke="#f8f2db" stroke-width="3"/>
</g>
<circle cx="${x}" cy="${y}" r="8" fill="#ff965f"/>
<g text-anchor="middle">
<g fill="#294441" font-size="17" font-family="monospace">${labels.join('')}</g>
<text fill="#f8f2db" font-family="Georgia,serif" font-size="49" y="8">${rest.utc.slice(11, 19)}</text>
<text fill="#f8f2db" font-family="monospace" font-size="14" y="40" letter-spacing="3">UTC</text>
</g></svg>\n`;
};
