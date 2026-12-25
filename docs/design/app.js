// Lazyagile prototype: sample data, screens and keys. No imports: it runs in prototype.html and in Node (test.mjs, show.mjs).
const R = 'red',
  G = 'green',
  Y = 'yellow',
  B = 'blue',
  M = 'magenta',
  C = 'cyan',
  g_ = 'grey';
const HEX = {
  black: '#2b2c33',
  red: '#ec7b80',
  green: '#93c47d',
  yellow: '#e2bd68',
  blue: '#7fb0ea',
  magenta: '#d08fe0',
  cyan: '#6cc7c0',
  grey: '#91919b',
  bg: '#17181c',
};
const I = {};
for (const [k, v] of Object.entries({
  run: 0xf070e,
  flag: 0xf023c,
  story: 0xf00c0,
  bug: 0xf00e4,
  box: 0xf0131,
  boxed: 0xf0132,
  ok: 0xf05e0,
  branch: 0xf062c,
  pr: 0xf04c2,
  merge: 0xf062d,
  epic: 0xf140b,
  at: 0xf0065,
  eye: 0xf0208,
  block: 0xf073a,
  user: 0xf0004,
  plus: 0xf0415,
  bell: 0xf009a,
  task: 0xf0134,
  running: 0xf0996,
  github: 0xf02a4,
  filter: 0xf0236,
  idea: 0xf0335,
  top: 0xf013f,
  up: 0xf0143,
  mid: 0xf01fc,
  down: 0xf0140,
  low: 0xf013c,
  cal: 0xf00ed,
  repo: 0xf0ccf,
  ship: 0xf0463,
  shield: 0xf0ecc,
  fail: 0xf0159,
  sync: 0xf04e6,
  bot: 0xf06a9,
  clock: 0xf0150,
  sub: 0xf060d,
  sprint: 0xf0679,
  pic: 0xf02e9,
  vid: 0xf0567,
  msg: 0xf0182,
}))
  I[k] = String.fromCodePoint(v);
I.gone = I.user;
I.spike = I.idea;
const kindsOf = (org) => ['story', 'bug', 'task', ...(org.jira ? ['spike'] : [])]; // spike: a type this sample site made for itself
const KIND = { spike: Y, sub: M, story: C, bug: R, task: B, idea: Y };
const len = (t) => [...t].length,
  cut = (t, n) =>
    n < 1
      ? ''
      : len(t) > n
        ? [...t]
            .slice(0, n - 1)
            .join('')
            .trimEnd() + '…'
        : t;
const tail = (t, n) => (len(t) > n ? '…' + [...t].slice(1 - n).join('') : t);
const wrap = (t, n) => {
  const o = [''];
  for (const w of t
    .split(/(?<=-)| /)
    .flatMap((q) =>
      len(q) > n
        ? [...q].reduce((l, ch) => (l[l.length - 1].length < n ? (l[l.length - 1] += ch) : l.push(ch), l), [''])
        : [q],
    )) {
    const l = o[o.length - 1],
      glue = l && !l.endsWith('-') ? ' ' : '';
    if (len(l + glue + w) <= n) o[o.length - 1] = l + glue + w;
    else o.push(w);
  }
  return o.filter(Boolean);
};
// Descriptions are plain text. A link is an address as it is, or [name](address). A picture or video is ![file name]; the file itself is kept by the server (S.files here).
const LINK =
    /!\[([^\]\n]+)\](?!\()|\[([^\]\n]+)\]\((https?:\/\/[^\s)]+)\)|https?:\/\/[^\s<>]+|(?<![\w/-])(?:[A-Za-z][A-Za-z0-9]{1,9}-\d+|[A-Za-z][\w.-]* [#!]\d+)(?![\w-])/g,
  isVideo = (n) => /\.(mp4|webm|mov|mkv|m4v|ogv)$/i.test(n),
  isPicture = (n) => /\.(png|jpe?g|gif|webp|svg|avif|bmp)$/i.test(n);
let REF = () => null; // finds the item or pull request behind a number in a text; the state on screen sets it
const links = (t) =>
  [...(t || '').matchAll(LINK)]
    .map((m) => [m, m[1] || m[3] || /^https?:/.test(m[0]) ? null : REF(m[0])])
    .filter(([m, ref]) => ref || m[1] || m[3] || /^https?:/.test(m[0]))
    .map(([m, ref], i) => {
      if (ref) return { i, at: m.index, n: m[0].length, name: m[0], url: 'item:' + m[0], ref, show: '' };
      const url = m[1] ? 'file:' + m[1] : m[3] || m[0].replace(/[.,;:!?)\]]+$/, '');
      return {
        i,
        at: m.index,
        n: m[1] || m[3] ? m[0].length : url.length,
        name: m[1] || m[2] || url.replace(/^https?:\/\/(www\.)?/, ''),
        url,
        file: m[1],
        show: m[1] ? `${isVideo(m[1]) ? I.vid : I.pic} ${m[1]}` : '',
      };
    });
function rich(t, w) {
  // lines of [text, link]
  const out = [];
  let no = 0;
  for (const par of t.split('\n')) {
    const words = [];
    let gap = 0,
      i = 0;
    const plain = (q) => {
      for (const m of q.matchAll(/\s+|\S+/g))
        if (/\s/.test(m[0])) gap = 1;
        else {
          let c = [...m[0]];
          while (c.length) {
            words.push([c.slice(0, w).join(''), '', gap]);
            gap = 0;
            c = c.slice(w);
          }
        }
    };
    for (const l of links(par)) {
      l.i = no++;
      plain(par.slice(i, l.at));
      (l.file ? [l.show] : l.name.split(/\s+/).filter(Boolean)).forEach((q, j) => {
        words.push([cut(q, w), l, j ? 1 : gap]);
      });
      gap = 0;
      i = l.at + l.n;
    }
    plain(par.slice(i));
    let line = [],
      n = 0;
    for (const [q, url, sp] of words) {
      const s = sp && n ? 1 : 0,
        last = line[line.length - 1];
      if (n + s + len(q) > w) {
        out.push(line);
        line = [[q, url]];
        n = len(q);
        continue;
      }
      if (last && last[1] === url) last[0] += (s ? ' ' : '') + q;
      else {
        if (s) line.push([' ', '']);
        line.push([q, url]);
      }
      n += s + len(q);
    }
    out.push(line);
  }
  return out;
}
const plural = (n, w) => `${n} ${w}${n === 1 ? '' : 's'}`;

let GIT = 'GitHub',
  HOURS = 0;
const own_ = (t) =>
  GIT !== 'GitLab'
    ? t
    : t
        .replace(/GitHub team/g, 'GitLab group')
        .replace(/([Pp])ull request/g, (q, p) => (p === 'P' ? 'Merge request' : 'merge request'))
        .replace(/\bPR(s?)\b/g, 'MR$1')
        .replace(/#(?=\d)/g, '!'); // what GitLab calls a pull request
const inHours = (t) =>
    !HOURS
      ? t
      : t.replace(/ ?\bpts\b/g, 'h').replace(/\b([Pp])oint(s?)\b/g, (q, p, z) => (p === 'P' ? 'Hour' : 'hour') + z),
  num = (v) => (v == null ? '–' : `${v}${HOURS ? 'h' : ''}`); // a board in Jira counts points or hours
const nm = (t) =>
  typeof t !== 'string'
    ? t
    : own_(inHours(GIT === 'GitHub' ? t : t.replaceAll(I.github, I.branch))).replace(/§?GitHub/g, (q) =>
        q[0] === '§' ? 'GitHub' : GIT,
      ); // § keeps the name as it is
class Grid {
  constructor(w, h) {
    this.w = w;
    this.h = h;
    this.wide = w >= 110;
    this.R = w - 2;
    this.B = h - 4;
    this.low = Math.max(0, 34 - h);
    this.end = h; // wide: room for a side panel. R, B: last column and row a screen uses. low: rows short of 34
    this.c = Array.from({ length: h }, () => Array.from({ length: w }, () => [' ', '', '', 0]));
  }
  put(x, y, t, fg = '', bold = 0, bg = '', url = '') {
    for (const ch of nm(t)) {
      if (y >= this.end && y < this.h) continue;
      if (y >= 0 && y < this.h && x >= 0 && x < this.w)
        this.c[y][x] = [ch, fg, bg || this.c[y][x][2], bold ? 1 : 0, url];
      else this.over = true;
      x++;
    }
    return x;
  }
  seq(x, y, ...ps) {
    for (const p of ps) x = Array.isArray(p) ? this.put(x, y, ...p) : this.put(x, y, p);
    return x;
  }
  right(x, y, ...ps) {
    this.seq(x - ps.reduce((n, p) => n + len(nm(Array.isArray(p) ? p[0] : p)), 0), y, ...ps);
  }
  fill(x, y, w, bg) {
    if (this.c[y] && y < this.end) for (let i = Math.max(0, x); i < x + w && i < this.w; i++) this.c[y][i][2] = bg;
  }
  clear(x, y, w, h) {
    for (let j = Math.max(0, y); j < y + h && j < this.h; j++)
      for (let i = Math.max(0, x); i < x + w && i < this.w; i++) this.c[j][i] = [' ', '', '', 0];
  }
  sel(x, y, w) {
    this.fill(x, y, w, 'black');
    this.put(x, y, '▌', M);
  }
  box(x, y, w, h, title, note = '', focus = false, tc) {
    const c = focus ? M : g_;
    this.put(x, y, '╭' + '─'.repeat(w - 2) + '╮', c);
    this.put(x, y + h - 1, '╰' + '─'.repeat(w - 2) + '╯', c);
    for (let j = y + 1; j < y + h - 1; j++) {
      this.put(x, j, '│', c);
      this.put(x + w - 1, j, '│', c);
    }
    title = cut(nm(title), w - 6);
    this.put(x + 2, y, ` ${title} `, tc ?? (focus ? M : ''), 1);
    if (note && len(nm(title)) + len(nm(note)) + 8 <= w) this.right(x + w - 2, y, [` ${note} `, g_]);
  }
  line(x, y, w) {
    this.put(x, y, '╌'.repeat(w), g_);
  }
  rows() {
    return this.c.map((row) => {
      const o = [];
      for (const [ch, f, b, bo, u = ''] of row) {
        const l = o[o.length - 1];
        if (l && l.f === f && l.b === b && l.bo === bo && l.u === u) l.t += ch;
        else o.push({ t: ch, f, b, bo, u });
      }
      return {
        runs: o.map(({ t, f, b, bo, u }) => {
          if (/^█+$/.test(t)) {
            t = ' '.repeat(t.length);
            b = f;
            f = '';
          } // solid cells as background: no hairlines in a browser
          return {
            t,
            ...(u.startsWith('file:') ? { f: u.slice(5) } : u ? { h: u } : {}),
            s: [
              u && 'text-decoration: underline',
              f && `color: ${HEX[f] || f}`,
              b && `background: ${HEX[b]}`,
              bo && 'font-weight: 700',
            ]
              .filter(Boolean)
              .join('; '),
          };
        }),
      };
    });
  }
  text() {
    return this.c.map((r) => r.map((c) => c[0]).join('')).join('\n') + '\n';
  }
}

// ---- a sample picture and video ---
const svg = (body) =>
  'data:image/svg+xml,' +
  encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 660" width="1200" height="660" font-family="Inter,Helvetica,Arial,sans-serif">${body}</svg>`,
  );
const tx = (x, y, n, c, t, more = '') =>
  `<text x="${x}" y="${y}" font-size="${n}" fill="${c}" text-anchor="middle" ${more}>${t}</text>`;
const PAGE =
    '<rect width="1200" height="660" fill="#eef1f6"/><rect width="1200" height="56" fill="#fff"/><circle cx="40" cy="28" r="12" fill="#7a5af5"/><text x="62" y="35" font-size="19" font-weight="700" fill="#1d2030">lazyagile</text>',
  CARD = '<rect x="380" y="130" width="440" height="400" rx="18" fill="#fff" stroke="#d9deea"/>';
const JOIN =
  CARD +
  '<circle cx="600" cy="205" r="34" fill="#7a5af5"/>' +
  tx(600, 215, 28, '#fff', 'P', 'font-weight="700"') +
  tx(600, 285, 27, '#1d2030', 'Join platform', 'font-weight="700"') +
  tx(600, 318, 17, '#5b6277', 'Mira invited you to the acme workspace') +
  '<rect x="430" y="352" width="340" height="50" rx="10" fill="#7a5af5"/>' +
  tx(600, 384, 18, '#fff', 'Accept invite', 'font-weight="700"') +
  '<rect x="430" y="416" width="340" height="50" rx="10" fill="#fff" stroke="#c9cfde"/>' +
  tx(600, 447, 18, '#1d2030', 'Sign in with GitHub') +
  tx(600, 502, 15, '#5b6277', 'This link stops working in 7 days');
const IN =
  CARD +
  '<circle cx="600" cy="250" r="44" fill="#2f9e62"/><path d="M580 251l14 14 27-29" fill="none" stroke="#fff" stroke-width="7"/>' +
  tx(600, 345, 28, '#1d2030', 'You are in', 'font-weight="700"') +
  tx(600, 380, 17, '#5b6277', 'Open your terminal and run lazyagile');
const anim = (a, v, k) =>
  `<animate attributeName="${a}" values="${v}" keyTimes="${k}" dur="8s" repeatCount="indefinite"/>`;
const CLIP =
  PAGE +
  `<g>${JOIN}${anim('opacity', '1;1;0;0;1', '0;.5;.55;.97;1')}</g><g opacity="0">${IN}${anim('opacity', '0;0;1;1;0', '0;.5;.55;.97;1')}</g><g><path d="M0 0v30l8-7 6 13 6-3-6-12h11z" fill="#1d2030" stroke="#fff" stroke-width="2"/><animateTransform attributeName="transform" type="translate" values="980 600;980 600;640 380;640 380;980 600" keyTimes="0;.1;.4;.9;1" dur="8s" repeatCount="indefinite"/></g><rect y="652" height="8" fill="#7a5af5">${anim('width', '0;1200', '0;1')}</rect>`;
const FILES = {
  'invite-screen.png': { w: 1200, h: 660, size: '84 KB', src: svg(PAGE + JOIN) },
  'invite-walkthrough.mp4': { secs: 8, size: '1.2 MB', src: svg(CLIP) },
};

// ---- sample data ------------------------------------------------------------------------------
const DAY = 864e5,
  day = (m, d, y = m > 9 ? 2026 : 2027) => Date.UTC(y, m - 1, d),
  TODAY = day(12, 22),
  D0 = day(11, 1);
const MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const WD = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'],
  isWork = (t) => ![0, 6].includes(new Date(t).getUTCDay()),
  nextWork = (t) => {
    do t += DAY;
    while (!isWork(t));
    return t;
  };
const workdays = (a, b) => {
    let n = 0;
    for (let t = a; t <= b; t += DAY) if (isWork(t)) n++;
    return n;
  },
  endBy = (t, n) => {
    for (; ; t += DAY) if (isWork(t) && --n <= 0) return t;
  },
  lenText = (n) => (n % 5 ? plural(n, 'workday') : plural(n / 5, 'week'));
const dstr = (t) => {
  const d = new Date(t),
    y = d.getUTCFullYear();
  return `${d.getUTCDate()} ${MON[d.getUTCMonth()]}${y > 2027 || y < 2026 ? ` ${y}` : ''}`;
};
const NOW = ['todo', 'prog', 'review', 'done'],
  runs = (d) => (d.also || []).map((a) => a.id),
  lists = (d) => [...NOW, ...d.plans.map((p) => p.id), ...runs(d), 'backlog', 'old'];
const COLS = [
  ['todo', 'To do', ''],
  ['prog', 'In progress', B],
  ['review', 'In review', Y],
  ['done', 'Done', G],
];
// Jira can have more columns than four. Ours stay the frame: review:test is the column Testing, and counts as in review
const JCOLS = [...COLS.slice(0, 3), ['review:test', 'Testing', C], ['review:ship', 'Ready to ship', C], COLS[3]],
  colsOf = (d) => (d.org && d.org.jira ? JCOLS : COLS),
  base = (l) => (l || '').split(':')[0],
  isNow = (l) => NOW.includes(base(l));
const spot = (d, k) => {
  const p = placeOf(d, k);
  return p === 'review' && d.items[k].col ? `review:${d.items[k].col}` : p;
};
const PLACE = {
    todo: ['To do', ''],
    prog: ['In progress', B],
    review: ['In review', Y],
    done: ['Done', G],
    backlog: ['Backlog', g_],
    old: ['Done', G],
  },
  flowing = (d) => !!(d.set || {}).flow, // the team works without sprints: the board just keeps running
  side = (d) => (flowing(d) ? ['todo'] : d.plans.map((p) => p.id)),
  hereText = (d) => (flowing(d) ? 'To do' : 'this sprint'), // what is beside the backlog
  nowName = (w) => w.name || `Sprint ${w.no}`,
  place = (d, l) =>
    PLACE[l] ||
    (runs(d).includes(l) && [nowName(d.also.find((a) => a.id === l).now), B]) ||
    (/:/.test(l) && JCOLS.find(([q]) => q === l).slice(1)) || [`Sprint ${d.plans.find((p) => p.id === l).no}`, ''];
// who made an item and how long ago; pull requests that bots open to update packages; what a finished sprint held
const madeBy = (items, no, who) => {
  for (const k in items) {
    const n = +k.split('-')[1],
      days = Math.max(1, Math.round((no - n) * 0.9)),
      it = items[k];
    it.made = [
      it.from && it.from !== 'platform' ? it.from : who[n % who.length],
      days > 20 ? `${Math.round(days / 7)}w` : `${days}d`,
    ];
  }
  return items;
};
const botPrs = (repos, n) =>
  repos.map((repo, i) => ({
    repo,
    n: n + 7 * i,
    title: `Update ${['esbuild', 'postgres driver', 'terminal colors', 'page templates', 'jwt', 'argument parser', 'site theme', 'queue client'][i]} to ${['0.25.1', '8.13', '5.4', '3.2', '9.0.3', '12.1', '2.7', '5.12'][i]}`,
    st: i === 1 ? 'fail' : i === 4 ? 'running' : 'ok',
    age: `${i + 1}d`,
  }));
const was = (key, ...l) => l.map(([n, title, pts, done]) => ({ k: `${key}-${n}`, title, pts, done: done || 0 }));
function sample(team = 'platform') {
  const items = {},
    on = (name, ...repos) => repos.map((repo) => ({ repo, name }));
  const add = (epic, ...rows) => {
    for (const [n, kind, title, pts, repo, who, more] of rows)
      items['LA-' + n] = { kind, title, pts, epic, src0: repo, who, subs: [], ...more };
  };
  add(
    'Invites and roles',
    [
      142,
      'story',
      'Accept an invite from a link',
      3,
      'server',
      'you',
      {
        br: on('feat/142-accept-invite', 'server', 'api', 'tui'),
        text: 'Someone with the link can join without being invited by name.\n\n![invite-screen.png]\n![invite-walkthrough.mp4]\nAll screens: [Invite designs](https://example.com/invite-designs)',
        subs: ['LA-143', 'LA-144', 'LA-145'],
        comments: [
          {
            n: 5,
            who: 'Mira',
            t: '1d',
            text: 'I moved the button up, see [the new version](https://example.com/invite-designs/2).',
          },
        ],
      },
    ],
    [
      138,
      'story',
      'Add teammates by GitHub username',
      5,
      'server',
      'you',
      {
        br: on('feat/138-add-by-username', 'server', 'infra', 'invites'),
        text: 'An admin types a GitHub username, and that person is in the next time they sign in.',
      },
    ],
    [
      139,
      'story',
      'Resend an expired invite',
      3,
      'server',
      'Mira',
      {
        br: on('feat/139-resend-invite', 'server'),
        text: 'One key sends a fresh invite when the old one has run out.',
      },
    ],
    [147, 'story', 'Choose a role when inviting', 3, 'tui', 'you'],
    [157, 'story', "Change a teammate's role", 5, 'server', 'Priya'],
    [159, 'story', 'Remove someone from a workspace', 3, 'server', ''],
    [133, 'story', 'List pending invites', 3, 'server', 'Priya'],
    [129, 'story', 'Roles for a workspace', 5, 'server', 'Mira'],
  );
  add(
    'Board polish',
    [
      151,
      'bug',
      'Cursor jumps after moving a card',
      2,
      'tui',
      'you',
      { br: on('fix/151-cursor-jumps', 'tui'), text: 'The cursor lands on the first card. It should follow the card.' },
    ],
    [156, 'bug', 'Long titles push points off screen', 1, 'tui', 'you'],
    [154, 'bug', 'Search misses closed items', 2, 'server', 'you'],
    [150, 'story', 'Undo the last move', 3, 'tui', 'Jonas'],
    [155, 'story', 'Save a filter as a view', 3, 'tui', ''],
    [127, 'bug', 'Colors clash in light themes', 3, 'tui', ''],
    [123, 'story', 'Compare two sprints', 3, 'tui', ''],
    [124, 'story', 'Collapse a column', 3, 'tui', 'Sam'],
    [121, 'bug', 'Crash on an empty sprint', 2, 'tui', 'Jonas'],
    [115, 'bug', 'Wrong week number', 2, 'tui', 'Sam'],
  );
  add(
    'Self-hosting',
    [
      120,
      'task',
      'Run migrations on server start',
      3,
      'server',
      'Jonas',
      {
        br: on('feat/120-run-migrations', 'server'),
        stuck: 'Waiting for a new test server',
        subs: ['LA-149'],
        comments: [
          {
            n: 3,
            who: 'Priya',
            t: '1d',
            text: 'LA-149 takes a backup before the migration runs, so we can go back if it fails.',
          },
          {
            n: 4,
            who: 'Jonas',
            t: '4h',
            text: '@you Should this hold up the release? The new test server is not here before Thursday.',
          },
        ],
      },
    ],
    [160, 'task', 'Write the self-hosting guide', 3, 'docs', 'you'],
    [153, 'story', 'Back up with one command', 5, 'server', 'Jonas'],
    [148, 'story', 'Use Postgres for storage', 8, 'server', 'Mira'],
    [128, 'story', 'Move a workspace to another server', 8, 'server', ''],
    [125, 'story', 'Single sign-on', 5, 'server', ''],
    [126, 'story', 'Ship one Docker image', 5, 'server', 'Jonas'],
  );
  add(
    'GitHub link',
    [
      152,
      'bug',
      'Webhook runs twice',
      2,
      'server',
      '',
      { text: 'The same webhook arrives twice when our first answer is slow.' },
    ],
    [141, 'story', 'Show PRs from forks', 3, 'server', ''],
    [140, 'story', 'Link a commit to an item', 5, 'server', ''],
    [137, 'story', 'Move cards when a release ships', 5, 'server', ''],
    [118, 'story', 'Link a PR to an item', 5, 'server', 'Priya'],
  );
  add(
    'Onboarding',
    [
      130,
      'story',
      'Onboarding checklist',
      2,
      'tui',
      'Priya',
      { waits: ['LA-142'], br: on('feat/130-onboarding-checklist', 'tui') },
    ],
    [135, 'story', 'Sign in with GitHub', 8, 'server', ''],
    [134, 'story', 'Tour for first-time users', 3, 'tui', ''],
  );
  add(
    'Launch week',
    [146, 'task', 'Record the demo video', 1, '', 'you'],
    [136, 'task', 'Write the launch post', 2, '', ''],
    [131, 'task', 'Pick a domain name', 1, '', ''],
    [119, 'task', 'Collect quotes from early users', 2, '', ''],
  );
  add('', [161, 'story', 'Export a sprint as Markdown', null, 'tui', '', { from: 'Jonas' }]);
  add(
    '',
    [
      162,
      'bug',
      'Paste drops the last line',
      null,
      'tui',
      '',
      { from: 'Sam', text: 'Pasting three lines into a description keeps only the first two.' },
    ],
    [
      116,
      'bug',
      'Long names break the invite page',
      1,
      'invites',
      '',
      {
        text: 'A workspace name over 40 letters pushes the button off the page.',
        subs: ['LA-122'],
        hist: [
          ['You', 'sent it to web', '', '1d'],
          [
            'Team web',
            'denied it',
            'The page is built by the invites service, which is yours. We only link to it.',
            '4h',
          ],
        ],
      },
    ],
    [
      117,
      'story',
      'Push message when a card is yours',
      3,
      '',
      '',
      {
        text: 'The phone app should say so when someone gives you a card.',
        hist: [['You', 'sent it to mobile', '', '1d']],
      },
    ],
    [
      132,
      'story',
      'Show the sprint goal on the web page',
      2,
      '',
      '',
      {
        text: 'People without the terminal app want to see the goal too.',
        hist: [
          ['You', 'sent it to web', '', '2d'],
          ['Team web', 'took it', '', '3h'],
        ],
      },
    ],
  );
  const child = (n, up, title, st, who, more) => {
    items['LA-' + n] = { kind: 'sub', parent: 'LA-' + up, title, st, who, pts: null, epic: '', subs: [], ...more };
  };
  child(143, 142, 'Validate the token', 'done', 'you');
  child(144, 142, 'Expire links after 7 days', 'review', 'Mira', {
    br: on('feat/144-expire-links', 'server'),
    text: 'A link stops working a week after it was made.',
  });
  child(145, 142, 'Show who sent the invite', 'todo', 'you');
  child(149, 120, 'Take a backup first', 'review', 'you', { br: on('feat/149-take-backup', 'server') });
  if (items['LA-142']) {
    items['LA-139'].links = [{ r: 'relate', id: 'LA-142' }];
    items['LA-142'].log = [
      { n: 1, who: 'Mira', m: 90, day: day(12, 18), note: 'Paired on the token' },
      { n: 2, who: 'you', m: 200, day: day(12, 21), note: '' },
    ];
    items['LA-138'].log = [{ n: 3, who: 'you', m: 310, day: day(12, 17), note: 'Three small pull requests' }];
    items['LA-144'].log = [{ n: 4, who: 'Mira', m: 45, day: day(12, 21), note: '' }];
  }
  items['LA-112'] = {
    kind: 'story',
    title: 'Show sprints as a calendar',
    pts: 5,
    epic: '',
    src0: '',
    who: '',
    subs: [],
    text: 'A month at a time, with one line per sprint.',
  };
  items['LA-107'] = {
    kind: 'bug',
    title: 'Bell rings twice',
    pts: 1,
    epic: 'Board polish',
    src0: '',
    who: '',
    subs: [],
  };
  child(122, 116, 'Try it with a 60 letter name', 'todo', '');
  const ls = (...n) => n.map((x) => 'LA-' + x);
  for (const k of ls(129, 133, 126, 124, 121, 118, 115))
    items[k].br = [{ repo: items[k].src0, name: `feat/${k.slice(3)}`, merged: true }];
  for (const k in items) delete items[k].src0;
  const pr = (group, repo, n, title, item, who, note, c, age) => ({
    group,
    repo,
    n,
    title,
    item: item ? 'LA-' + item : '',
    who,
    note,
    c,
    age,
  });
  const vu = (sev, name, why, repos, ready, left, due, more) => ({ sev, name, why, repos, ready, left, due, ...more });
  const d = {
    team,
    items,
    no: 163,
    clock: 0,
    bots: botPrs(['server', 'api', 'tui', 'invites', 'auth', 'cli', 'docs', 'worker'], 430),
    loose: [
      { repo: 'server', name: 'mira/try-postgres' },
      { repo: 'tui', name: 'jonas/light-theme' },
      { repo: 'docs', name: 'self-hosting-notes' },
    ],
    closed: [
      { k: 'LA-112', t: '6d', who: 'Mira', was: 'backlog' },
      { k: 'LA-107', t: '3w', who: 'Sam', was: 'backlog' },
    ],
    risks: [
      {
        v: {
          sev: 'medium',
          name: 'request',
          why: 'No longer maintained',
          repos: ['cli'],
          ready: 0,
          left: 58,
          due: 'Feb 18',
        },
        why: 'Only a test script uses it',
        who: 'Priya',
        t: '12d',
      },
    ],
    eold: [
      {
        n: 'First boards',
        text: 'A team can see its own work in the terminal.',
        who: 'Jonas',
        base: 12,
        start: day(11, 2),
        goal: day(11, 27),
        end: day(11, 25),
      },
    ],
    todo: ls(147, 160, 156, 130),
    prog: ls(142, 151, 120),
    review: ls(138, 139),
    done: ls(129, 133, 126, 124, 121, 118, 115),
    today: TODAY,
    now: { no: 14, goal: 'Anyone can join a workspace from a link', weeks: 2, day: 7, start: day(12, 14) },
    old: [],
    past: [
      {
        no: 11,
        start: day(11, 2),
        weeks: 2,
        done: 40,
        total: 47,
        mid: [2, 10],
        goal: 'First boards in daily use',
        items: was(
          'LA',
          [61, 'Move a card with the keyboard', 8, 1],
          [63, 'Four columns on the board', 5, 1],
          [64, 'Open a card', 5, 1],
          [66, 'Points on a card', 3, 1],
          [68, 'Keep the board live', 8, 1],
          [70, 'Add an item', 3, 1],
          [71, 'Give an item to someone', 3, 1],
          [73, 'Undo and redo', 5, 1],
          [74, 'Find any item', 7],
        ),
      },
      {
        no: 12,
        start: day(11, 16),
        weeks: 2,
        done: 40,
        total: 42,
        goal: 'Move cards from GitHub',
        items: was(
          'LA',
          [76, 'Connect a repository', 8, 1],
          [78, 'Make a branch from an item', 8, 1],
          [79, 'Show pull requests on a card', 8, 1],
          [81, 'Close an item when it merges', 8, 1],
          [83, 'Read checks from GitHub', 8, 1],
          [84, 'Show who reviews', 2],
        ),
      },
      {
        no: 13,
        start: day(11, 30),
        weeks: 2,
        done: 43,
        total: 45,
        goal: 'Search that finds everything',
        items: was(
          'LA',
          [74, 'Find any item', 7, 1],
          [84, 'Show who reviews', 2, 1],
          [88, 'Search in descriptions', 8, 1],
          [90, 'Filter by person', 5, 1],
          [91, 'Filter by repository', 5, 1],
          [93, 'Go to an item by its number', 3, 1],
          [95, 'Epics with dates', 8, 1],
          [97, 'Late epics stand out', 5, 1],
          [99, 'Remember the last filter', 2],
        ),
      },
    ],
    plans: [
      { id: 's15', no: 15, goal: 'Teams can run it on their own server', weeks: 2 },
      { id: 's16', no: 16, goal: '', weeks: 2 },
    ],
    s16: [],
    s15: ls(148, 153, 157, 150, 154, 146),
    backlog: ls(159, 155, 152, 141, 135, 136, 140, 134, 128, 131, 127, 137, 125, 123, 119, 161, 162),
    // base: finished before this sprint. other: open in another team
    epics: [
      {
        n: 'Invites and roles',
        text: 'Anyone on a team can bring in the people they work with, and decide what each of them may do.\n\nDone when a new teammate can join from a link or be added by GitHub username.\n\n![invite-screen.png]\nAll screens: [Invite designs](https://example.com/invite-designs)',
        comments: [{ n: 7, who: 'Mira', t: '3d', text: 'Sales promised this to two customers for January.' }],
        who: 'Mira',
        base: 7,
        start: day(11, 9),
        goal: day(1, 15),
      },
      {
        n: 'Self-hosting',
        text: 'A company can run Lazyagile on its own server, with one download and no other services to set up.',
        base: 7,
        start: day(11, 2),
        goal: day(1, 29),
      },
      {
        n: 'Onboarding',
        text: 'A new user moves their first card within five minutes, without reading the docs.',
        base: 2,
        other: 2,
        teams: ['mobile'],
        start: day(12, 14),
        goal: day(1, 29),
      },
      { n: 'Launch week', base: 1, start: day(12, 14), goal: day(2, 8) },
      { n: 'Board polish', base: 9, start: day(11, 2), goal: day(2, 12) },
      { n: 'GitHub link', base: 4, start: day(11, 30), goal: day(2, 19) },
    ],
    // sent: what we gave other teams and still follow. An item of ours keeps its data in items; own says so.
    sent: [
      { id: 'LA-117', own: 1, team: 'mobile', age: '1d', st: 'wait' },
      { id: 'LA-132', own: 1, team: 'web', age: '2d', st: 'taken', took: '3h' },
    ],
    news: [
      {
        id: 'MB-52',
        kind: 'bug',
        title: 'Sign-in token expires too early',
        from: 'mobile',
        age: '1d',
        pri: 2,
        seen: 'sent by team mobile',
        text: 'People are signed out of the phone app after an hour. The token should last 30 days.',
        comments: [{ n: 2, who: 'Priya', t: '4h', text: 'I can see it in the server log too.' }],
      },
      {
        id: 'WEB-31',
        kind: 'idea',
        title: 'Send webhooks through a proxy',
        from: 'web',
        via: 'web',
        age: '3d',
        seen: 'sent by team web',
        text: 'Our network only lets traffic out through a proxy. A setting for it would be enough.',
      },
      {
        id: 'LA-116',
        own: 1,
        kind: 'bug',
        title: 'Long names break the invite page',
        from: 'web',
        age: '4h',
        epic: '',
        text: items['LA-116'].text,
        back: { team: 'web', why: 'The page is built by the invites service, which is yours. We only link to it.' },
      },
    ],
    needs: [
      {
        ic: 'eye',
        c: Y,
        a: 'Mira asks for your review on #91',
        b: 'LA-139  Resend an expired invite',
        t: '2h',
        key: 'LA-139',
      },
      { ic: 'user', c: M, a: 'Priya gave you LA-156', b: 'Long titles push points off screen', t: '3h', key: 'LA-156' },
      {
        ic: 'fail',
        c: R,
        a: 'Team web denied LA-116',
        b: 'The page is built by the invites service, which is yours.',
        t: '4h',
        key: 'LA-116',
      },
      {
        ic: 'at',
        c: C,
        a: 'Jonas mentioned you in LA-120',
        b: '"Should this hold up the release?"',
        t: '4h',
        key: 'LA-120',
      },
      {
        ic: 'pr',
        c: G,
        a: 'Your #85 is approved',
        b: 'LA-138  Add teammates by GitHub username',
        t: '4h',
        key: 'LA-138',
        pr: { repo: 'server', n: 85 },
        st: 'approved',
      },
      {
        ic: 'block',
        c: R,
        a: 'LA-130 is waiting on your LA-142',
        b: 'Onboarding checklist, Priya',
        t: '1d',
        key: 'LA-130',
      },
    ],
    feed: [
      ['14:02', 'eye', Y, 'Mira', ' moved LA-139 to review'],
      ['13:47', 'merge', G, '#84 merged', ', LA-133 is done'],
      ['13:30', 'plus', B, 'Jonas', ' added LA-161 to backlog'],
      ['12:58', 'branch', C, 'Priya', ' branched from LA-130'],
      ['11:20', 'ok', G, 'Mira', ' finished LA-129'],
      ['10:41', 'bug', R, 'Sam', ' reported LA-156'],
      ['09:15', 'run', M, 'Jonas', ' started LA-120'],
    ],
    prs: [
      pr('review', 'infra', 57, 'Rotate the signing keys', 138, '', '', R, '4d'),
      pr('review', 'api', 412, 'Rate limit invite links', 142, 'Jonas', '', '', '2d'),
      pr('review', 'api', 415, 'Index members by workspace', 0, 'Mira', '', '', '1d'),
      pr('review', 'invites', 33, 'Retry failed invites', 138, '', '', R, '6h'),
      pr('review', 'docs', 18, 'Document the invite API', 0, 'Priya', '', '', '3h'),
      {
        ...pr('review', 'server', 91, 'Resend an expired invite', 139, 'you', '', M, '2h'),
        comments: [
          {
            n: 12,
            who: 'Mira',
            pub: 1,
            t: '2h',
            text: 'The old link stops working as soon as a new one is sent. Is that what we want?',
          },
        ],
      },
      pr('author', 'auth', 120, 'Expire sessions on a new role', 0, 'Jonas', 'changes', Y, '3d'),
      pr('author', 'api', 409, 'Split the members endpoint', 0, 'Priya', 'checks', R, '2d'),
      pr('author', 'server', 90, 'Fix focus order in dialogs', 0, 'Mira', 'conflicts', R, '1d'),
      pr('author', 'server', 88, 'Accept an invite from a link', 142, 'you', 'running', Y, '1d'),
      pr('author', 'billing', 64, 'Round up partial seats', 0, 'Sam', 'changes', Y, '5h'),
      pr('ready', 'gateway', 29, 'Drop the old health route', 0, 'Sam', '', '', '2d'),
      pr('ready', 'auth', 118, 'Log failed token checks', 0, 'Jonas', '', '', '1d'),
      pr('ready', 'server', 85, 'Add teammates by GitHub username', 138, 'you', '', M, '4h'),
    ],
    vulns: [
      vu('critical', 'openssl', 'Reads past a buffer', ['gateway', 'api', 'worker'], 2, 1, 'tomorrow', { failing: 1 }),
      vu('high', 'jsonwebtoken', 'Accepts unsigned tokens', ['auth', 'api'], 2, 4, '4 days'),
      vu(
        'high',
        'node image',
        'Outdated system packages',
        ['server', 'invites', 'worker', 'billing'],
        0,
        12,
        '12 days',
      ),
      vu('high', 'axios', 'Leaks headers on redirect', ['server', 'invites'], 0, 25, '25 days', { on: 'Mira' }),
      vu('medium', 'lodash', 'Slow on crafted input', ['server'], 1, 41, 'Feb 1'),
      vu('medium', 'postgres', 'Logs contain passwords', ['infra'], 0, 60, 'Feb 20'),
      vu('medium', 'markdown', 'Allows script in links', ['docs'], 1, 77, 'Mar 9'),
      vu('low', 'semver', 'Slow on long versions', ['cli'], 1, 0, ''),
      vu('low', 'minimist', 'Can alter defaults', ['cli', 'tui'], 0, 0, ''),
    ],
    wait: { billing: 1, auth: 1, api: 2 },
  };
  for (const [n, pri, due] of [
    [142, 2, day(12, 24)],
    [151, 1],
    [156, 4],
    [147, 3, day(12, 29)],
    [138, 3, day(12, 21)],
    [120, 2],
    [159, 3, day(1, 8)],
    [152, 2],
    [136, 3, day(2, 1)],
    [131, 5],
    [145, 3, day(12, 23)],
  ]) {
    const it = items[`LA-${n}`];
    if (pri !== 3) it.pri = pri;
    if (due) it.due = due;
  }
  madeBy(items, 163, ['Jonas', 'Mira', 'Sam', 'Priya', 'You']);
  if (team !== 'platform') {
    d.sent = [];
    d.news = [];
    d.needs = d.needs.filter((n) => n.ic !== 'fail');
    for (const e of d.epics) {
      delete e.teams;
      delete e.other;
    }
  }
  return d; // a company without GitHub teams
}
const REPOS = [
  ['billing', '31h', '▃▃▄▄▅', 'v3.2.0', 'v3.3.0', '1h'],
  ['gateway', '36h', '▄▄▅▆▆', 'v0.9.4', 'v0.9.4', '4d'],
  ['api', '34h', '▃▃▄▆▇', 'v2.14.0', 'v2.15.0', '1d'],
  ['auth', '29h', '▃▄▄▅▅', 'v1.9.2', 'v1.9.3', '2m'],
  ['infra', '44h', '▂▃▅▆█', 'Dec 18', 'Dec 18', '4d'],
  ['worker', '16h', '▂▂▃▂▂', 'v2.2.1', 'v2.2.1', '5h'],
  ['server', '21h', '▃▃▃▃▃', 'v5.3.1', 'v5.3.1', '40m'],
  ['invites', '18h', '▃▂▃▂▂', 'v1.4.0', 'v1.4.0', '1d'],
  ['docs', '6h', '▁▁▂▁▁', 'Dec 21', '', '1d'],
  ['tui', '25h', '▄▃▃▄▃', 'v4.8.0', 'v4.8.0', '13d'],
  ['cli', '12h', '▂▂▁▂▂', 'v1.1.0', '', '8d'],
  ['design-kit', '9h', '▁▂▁▁▁', 'v0.6.2', '', '11d'],
].map(([n, cycle, spark, live, stage, age]) => ({ n, cycle, spark, live, stage, age }));
// the second sample team. Work goes back and forth between the two when you switch
function sampleWeb() {
  const items = {},
    add = (epic, ...rows) => {
      for (const [n, kind, title, pts, who, more] of rows)
        items['WEB-' + n] = { kind, title, pts, epic, who, subs: [], ...more };
    },
    ls = (...n) => n.map((x) => 'WEB-' + x),
    br = (name, ...repos) => ({ br: repos.map((repo) => ({ repo, name })) });
  add(
    'Web board',
    [
      24,
      'story',
      'Drag a card between columns',
      5,
      'you',
      {
        ...br('feat/24-drag-card', 'web-app', 'ui-kit'),
        text: 'It should feel the same as H and L in the terminal.',
        subs: ['WEB-35'],
        comments: [
          {
            n: 6,
            who: 'Lea',
            t: '5h',
            text: 'On a phone you need to hold the card for a moment first, or scrolling moves it.',
          },
        ],
      },
    ],
    [27, 'story', 'Open a card from a link', 3, 'Lea', br('feat/27-open-card', 'web-app')],
    [29, 'bug', 'Board jumps when a card loads', 2, 'you'],
    [30, 'story', 'Show who is looking at the board', 3, ''],
    [22, 'story', 'Four columns on a phone', 3, 'Tomas'],
  );
  add(
    'Sign-in page',
    [25, 'story', 'Sign in with a passkey', 5, 'Tomas', br('feat/25-passkey', 'web-app')],
    [28, 'story', 'Remember this device', 3, 'Lea'],
    [32, 'bug', 'Back button signs you out', 2, ''],
    [21, 'story', 'Sign in with GitHub', 5, 'Mira'],
  );
  add(
    'Public site',
    [26, 'task', 'Write the pricing page', 2, 'Mira'],
    [23, 'task', 'New screenshots', 1, 'Lea'],
    [
      33,
      'story',
      'Show the sprint goal on the web page',
      2,
      'you',
      { from: 'platform', text: 'People without the terminal app want to see the goal too.' },
    ],
  );
  add(
    '',
    [
      31,
      'story',
      'Send webhooks through a proxy',
      null,
      '',
      {
        text: 'Our network only lets traffic out through a proxy. A setting for it would be enough.',
        hist: [['You', 'sent it to platform', '', '3d']],
      },
    ],
    [34, 'story', 'Print a sprint', null, '', { from: 'Lea' }],
  );
  items['WEB-35'] = {
    kind: 'sub',
    parent: 'WEB-24',
    title: 'Show where the card lands',
    st: 'todo',
    who: 'you',
    pts: null,
    epic: '',
    subs: [],
  };
  for (const k of ls(21, 22, 23))
    if (k !== 'WEB-23') items[k].br = [{ repo: 'web-app', name: `feat/${k.slice(4)}`, merged: true }];
  const pr = (group, repo, n, title, item, who, note, c, age) => ({
    group,
    repo,
    n,
    title,
    item: item ? 'WEB-' + item : '',
    who,
    note,
    c,
    age,
  });
  return {
    team: 'web',
    items: madeBy(items, 36, ['Lea', 'Tomas', 'Mira']),
    no: 36,
    clock: 0,
    bots: botPrs(['web-app', 'ui-kit', 'web-site'], 210),
    loose: [{ repo: 'web-app', name: 'lea/share-link' }],
    closed: [],
    risks: [],
    eold: [],
    todo: ls(29, 33, 28),
    prog: ls(24, 25),
    review: ls(27),
    done: ls(21, 22, 23),
    today: TODAY,
    now: { no: 8, goal: 'The board works in a browser', weeks: 2, day: 7, start: day(12, 14) },
    old: [],
    past: [
      {
        no: 5,
        start: day(11, 2),
        weeks: 2,
        done: 22,
        total: 26,
        goal: 'First page online',
        items: was(
          'WEB',
          [3, 'Set up the web app', 8, 1],
          [4, 'Sign-in page', 8, 1],
          [6, 'Page for one team', 6, 1],
          [7, 'Dark mode', 4],
        ),
      },
      {
        no: 6,
        start: day(11, 16),
        weeks: 2,
        done: 26,
        total: 27,
        goal: 'Read a board',
        items: was(
          'WEB',
          [7, 'Dark mode', 4, 1],
          [9, 'Show the board', 8, 1],
          [11, 'Show a card', 8, 1],
          [12, 'Live changes', 6, 1],
          [13, 'Page title', 1],
        ),
      },
      {
        no: 7,
        start: day(11, 30),
        weeks: 2,
        done: 27,
        total: 29,
        goal: 'Change a card',
        items: was(
          'WEB',
          [13, 'Page title', 1, 1],
          [15, 'Edit a title', 8, 1],
          [16, 'Change who has it', 8, 1],
          [18, 'Change points', 5, 1],
          [19, 'Undo', 5, 1],
          [20, 'Print a card', 2],
        ),
      },
    ],
    plans: [{ id: 's9', no: 9, goal: 'Anyone can sign in', weeks: 2 }],
    s9: ls(30, 32),
    backlog: ls(26, 34),
    epics: [
      {
        n: 'Web board',
        text: 'Everything you can do on the board in the terminal, in a browser.',
        base: 4,
        start: day(11, 9),
        goal: day(1, 22),
      },
      { n: 'Sign-in page', base: 2, start: day(11, 30), goal: day(1, 29) },
      { n: 'Public site', base: 3, start: day(12, 7), goal: day(2, 5) },
    ],
    sent: [{ id: 'WEB-31', own: 1, team: 'platform', age: '3d', st: 'wait', given: 1 }],
    news: [],
    needs: [
      {
        ic: 'eye',
        c: Y,
        a: 'Lea asks for your review on #204',
        b: 'WEB-27  Open a card from a link',
        t: '3h',
        key: 'WEB-27',
      },
      { ic: 'user', c: M, a: 'Lea gave you WEB-29', b: 'Board jumps when a card loads', t: '1d', key: 'WEB-29' },
    ],
    feed: [
      ['13:20', 'eye', Y, 'Lea', ' moved WEB-27 to review'],
      ['11:05', 'plus', B, 'Lea', ' added WEB-34 to backlog'],
      ['09:40', 'run', M, 'Tomas', ' started WEB-25'],
    ],
    prs: [
      pr('review', 'web-app', 204, 'Open a card from a link', 27, 'you', '', M, '3h'),
      pr('review', 'ui-kit', 41, 'Card that can be dragged', 24, 'Mira', '', '', '1d'),
      pr('author', 'web-app', 206, 'Sign in with a passkey', 25, 'Tomas', 'checks', R, '5h'),
      pr('ready', 'web-site', 77, 'Smaller pictures', 0, 'Lea', '', '', '1d'),
    ],
    vulns: [
      {
        sev: 'high',
        name: 'vite',
        why: 'Serves private files',
        repos: ['web-app', 'web-site'],
        ready: 1,
        left: 9,
        due: '9 days',
      },
      { sev: 'low', name: 'postcss', why: 'Slow on odd styles', repos: ['ui-kit'], ready: 1, left: 0, due: '' },
    ],
    wait: { 'web-app': 2 },
  };
}
// Teams come from GitHub: who is in one, and the repositories it is a maintainer of. key starts the item numbers. slow: rows with a red cycle time
const TEAM = {
  platform: {
    key: 'LA',
    people: ['you', 'Mira', 'Jonas', 'Priya', 'Sam'],
    repos: REPOS,
    look: 6,
    order: [
      'billing',
      'auth',
      'api',
      'server',
      'worker',
      'invites',
      'docs',
      'gateway',
      'infra',
      'cli',
      'design-kit',
      'tui',
    ],
    online: 4,
    before: [13, 11, 10, 9],
    now: [14, 19, 9, 8],
    bots: 8,
    week: [5, 4, 3, 0, 0, 6, 5],
    bad: 'billing',
    was: '20 a week before, 5% failed',
    pace: [
      ['Cycle time', '28h', '▂▂▃▃▃▅▆▇', '+7h', R],
      ['Lead time', '50h', '▃▃▃▄▄▅▆▇', '+7h', R],
      ['Deploys a week', '23', '▄▄▅▄▅▆▆▇', '+3', G],
      ['Failed deploys', '4%', '▄▃▃▄▂▃▂▂', '-1%', G],
      ['Items a week', '11', '▄▅▄▅▅▄▅▅', 'same', g_],
    ],
  },
  web: {
    key: 'WEB',
    people: ['you', 'Mira', 'Lea', 'Tomas'],
    look: 1,
    online: 3,
    before: [12, 9, 6, 4],
    now: [11, 6, 5, 3],
    bots: 3,
    week: [2, 1, 2, 0, 0, 2, 1],
    was: '7 a week before, none failed',
    repos: [
      ['web-app', '17h', '▄▄▃▃▂', 'v2.8.0', 'v2.9.0', '6h'],
      ['ui-kit', '11h', '▂▂▂▂▂', 'v1.12.0', '', '2d'],
      ['web-site', '8h', '▂▁▂▁▁', 'Dec 21', 'Dec 21', '1d'],
      ['browser-ext', '14h', '▂▂▁▂▂', 'v0.4.1', '', '9d'],
      ['status-page', '5h', '▁▁▁▁▁', 'Dec 2', '', '20d'],
    ].map(([n, cycle, spark, live, stage, age]) => ({ n, cycle, spark, live, stage, age })),
    pace: [
      ['Cycle time', '22h', '▆▅▅▄▄▃▃▃', '-5h', G],
      ['Lead time', '25h', '▆▆▅▅▄▄▃▃', '-6h', G],
      ['Deploys a week', '8', '▄▄▅▄▅▅▅▅', '+1', G],
      ['Failed deploys', '0%', '▂▁▁▂▁▁▁▁', 'same', g_],
      ['Items a week', '7', '▄▄▅▄▅▄▅▅', 'same', g_],
    ],
  },
};
TEAM.platform.more = ['reports'];
TEAM.web.more = ['admin-panel', 'blog'];
TEAM.acme = { ...TEAM.platform, everyone: 1 };
for (const t of Object.values(TEAM)) t.order ||= t.repos.map((r) => r.n);
// Every GitHub team of the sample company: people, repositories it maintains, how many more it can only write to
const GH = {
  platform: [5, 12, 1],
  web: [4, 5, 2],
  mobile: [4, 0, 3],
  data: [3, 3, 0],
  design: [2, 1, 1],
  sdk: [3, 3, 1],
  security: [2, 1, 4],
  support: [3, 1, 1],
  'all-engineers': [31, 0, 338],
};
const FOLK = ['Mira', 'Jonas', 'Priya', 'Sam', 'Lea', 'Tomas', 'Nora', 'Oskar'],
  ROLES_ = {
    GitHub: ['maintain or admin', 'write, maintain or admin'],
    GitLab: ['maintainer or owner', 'developer, maintainer or owner'],
    Forgejo: ['admin', 'write or admin'],
  },
  roleName = (org, r = org.role) => ROLES_[org.git || 'GitHub'][r === 'write' ? 1 : 0],
  cap1 = (t) => t[0].toUpperCase() + t.slice(1);
// what an admin of the company decides, the same for every team: hidden teams, teams made by hand, the GitHub role that counts
const newOrg = (plain, more) => ({
  git: 'GitHub',
  jira: 0,
  sso: 0,
  ...more,
  gone: {},
  plain,
  role: 'maintain',
  hidden: plain ? [] : ['all-engineers'],
  lone: 0,
  boss: ['you', 'Jonas'],
  out: [],
  token: TODAY + 9 * DAY,
  made: [],
  cn: 100,
  nudges: [{ repo: 'billing', n: 64, to: 'Sam', by: 'Mira', t: '2h', st: 'needs changes' }],
});
function teamOf(org, n) {
  const T = teamAll(org, n),
    out = org.gone[n];
  return out ? { ...T, people: T.people.filter((q) => !out.includes(q)) } : T;
}
function teamAll(org, n) {
  const m = org.made.find((t) => t.n === n);
  if (m)
    return {
      key: m.key,
      made: 1,
      people: ['you', ...m.people],
      repos: [],
      order: [],
      look: 0,
      online: 1,
      before: [0, 0, 0, 0],
      now: [0, 0, 0, 0],
      pace: [],
      week: [],
      bots: 0,
      was: '',
    };
  const T = TEAM[n];
  if (org.role !== 'write') return T;
  return (T.wide ||= {
    ...T,
    repos: [
      ...T.repos,
      ...T.more.map((q) => ({ n: q, cycle: '10h', spark: '▂▂▂▁▂', live: 'v1.3.0', stage: '', age: '6d' })),
    ],
    order: [...T.order, ...T.more],
  });
}
const from_ = (org) => (org.jira ? 'Jira' : 'GitHub'); // who says what teams there are
const allTeams = (org) => [...(org.sso ? [] : org.plain ? ['acme'] : Object.keys(GH)), ...org.made.map((t) => t.n)],
  shown = (org) => allTeams(org).filter((t) => !org.hidden.includes(t)),
  yours = (org) =>
    shown(org).filter((t) => (!org.sso && ['acme', 'platform', 'web'].includes(t)) || org.made.some((m) => m.n === t));
const sizeOf = (org, n) => {
  const g = !org.plain && !org.sso && GH[n];
  if (g) return [g[0], g[1] + (org.role === 'write' ? g[2] : 0)];
  const T = teamOf(org, n);
  return [T.people.length, T.repos.length];
};
function blank(team) {
  return {
    team,
    items: {},
    no: 1,
    clock: 0,
    todo: [],
    prog: [],
    review: [],
    done: [],
    today: TODAY,
    now: { no: 0, goal: '', weeks: 2, day: 7, start: day(12, 14), idle: true },
    old: [],
    past: [],
    plans: [],
    backlog: [],
    epics: [],
    sent: [],
    news: [],
    needs: [],
    feed: [],
    prs: [],
    vulns: [],
    wait: {},
    bots: [],
    loose: [],
    closed: [],
    risks: [],
    eold: [],
  };
}
// GitHub says which repositories a team has. A board in Jira and a team made by hand have those where a branch or pull request carries one of their numbers
const carried = (d) => [
    ...new Set([
      ...Object.values(d.items).flatMap((it) => (it.br || []).map((b) => b.repo)),
      ...d.prs.filter((p) => p.item).map((p) => p.repo),
    ]),
  ],
  loose_ = (d) => !!d.org.jira || !!d.org.sso;
function tm(d) {
  const T = teamOf(d.org, d.team);
  if (!loose_(d)) return T;
  const off = d.repoHide || [],
    has = T.repos.map((q) => q.n),
    ns = [...new Set([...has, ...carried(d), ...(d.repoAdd || [])])].filter((n) => !off.includes(n));
  if (ns.length === has.length && !off.length) return T;
  const all = [...TEAM.platform.repos, ...TEAM.web.repos];
  return {
    ...T,
    repos: ns.map(
      (n) => all.find((q) => q.n === n) || { n, cycle: '10h', spark: '▂▂▂▁▂', live: 'v1.3.0', stage: '', age: '6d' },
    ),
    order: [...T.order.filter((n) => ns.includes(n)), ...ns.filter((n) => !T.order.includes(n))],
    look: T.repos.slice(0, T.look).filter((q) => ns.includes(q.n)).length,
    bad: ns.includes(T.bad) ? T.bad : '',
  };
}
const reposIn = (d) =>
    tm(d)
      .repos.map((r) => r.n)
      .sort(),
  numOf = (k) => k.split('-')[1];
// repositories you can push to that no team of yours maintains
const REST = [
  'admin-panel',
  'analytics',
  'android-app',
  'blog',
  'data-pipeline',
  'examples',
  'exports',
  'feature-flags',
  'helm-charts',
  'identity',
  'ios-app',
  'load-tests',
  'notifications',
  'push-service',
  'reports',
  'sdk-go',
  'sdk-js',
  'sdk-python',
  'search-index',
  'support-tools',
  'terraform',
];
const ANY = [...new Set([...TEAM.platform.repos, ...TEAM.web.repos].map((r) => r.n).concat(REST))].sort();
// how important an item is: 1 to 5 like in Jira, 3 when nobody chose. Lists show it only when it isn't Medium
const PRIO = [
    '',
    ['Highest', 'top', R],
    ['High', 'up', R],
    ['Medium', 'mid', Y],
    ['Low', 'down', B],
    ['Lowest', 'low', B],
  ],
  prioOf = (it) => it.pri || 3,
  prioMark = (it) => (prioOf(it) === 3 ? [] : [' ', [I[PRIO[it.pri][1]], PRIO[it.pri][2]]]),
  prioText = (it) => {
    const [n, ic, c] = PRIO[prioOf(it)];
    return [`${I[ic]} ${n}`, c];
  };
const prioMenu = (S, title, now, act) =>
  menu(
    S,
    title,
    PRIO.slice(1).map(([n], i) => [String(i + 1), n, i + 1 === now ? 'now' : '', G]),
    (o) => act(+o),
    S.org.jira ? 'These are the priorities of your Jira.' : 'Lists mark everything that is not Medium.',
  );
// an item can have a day it is due. Red when that day has passed, yellow in the last three days
const dueIn = (d, it) => Math.round((it.due - d.today) / DAY),
  dueWord = (d, it) => ({ 0: 'today', 1: 'tomorrow' })[dueIn(d, it)] || dstr(it.due),
  dueColor = (d, it) => (dueIn(d, it) < 0 ? R : dueIn(d, it) <= 3 ? Y : g_);
const dueMark = (d, k, long) => {
    const it = d.items[k];
    return !it.due || isDone(d, k) ? [] : [' ', [I.cal + (long ? ` ${dueWord(d, it)}` : ''), dueColor(d, it)]];
  },
  lenOf = (ps) => ps.reduce((n, p) => n + len(Array.isArray(p) ? p[0] : p), 0);
function dueLate(d, k) {
  // is it planned to end after its day? What to say about it, or nothing
  const it = d.items[k],
    i = it.due && !flowing(d) && !isDone(d, k) ? endsIn(d)[it.parent || k] : undefined;
  if (!i) return '';
  const end = endOf(d, i);
  return end <= it.due
    ? ''
    : placeOf(d, k) === 'backlog'
      ? `. At the usual pace the backlog gets there by ${dstr(end)}`
      : `, but Sprint ${seq(d, i).no || d.now.no + i} ends ${dstr(end)}`;
}
function readDay(d, t) {
  // 4 Jan, today, tomorrow or a weekday
  t = t.trim().toLowerCase();
  if (t === 'today') return d.today;
  if (t === 'tomorrow') return d.today + DAY;
  const on = t.match(/^(?:in |\+ ?)(\d{1,3}) ?(d|w)?(?:ays?|eeks?)?$/);
  if (on) return d.today + on[1] * (on[2] === 'w' ? 7 : 1) * DAY;
  const w = t.length > 2 ? WD.findIndex((n) => n.toLowerCase().startsWith(t)) : -1;
  if (w >= 0) {
    let q = d.today + DAY;
    while (new Date(q).getUTCDay() !== w) q += DAY;
    return q;
  }
  return parseDate(t);
}
// time spent on an item: a list of who, how long, which day and a note. One timer per person
const took = (m) =>
    `${m >= 60 ? `${Math.floor(m / 60)}h` : ''}${m >= 60 && m % 60 ? ' ' : ''}${m % 60 || m < 60 ? `${m % 60}m` : ''}`,
  logged = (d, k) => (d.items[k].log || []).reduce((n, q) => n + q.m, 0),
  ran = (S) => Math.max(0, Math.floor((Date.now() - S.timer.from) / 6e4)),
  LONG = 600;
const timed = (S, k) => !!S.timer && S.timer.k === k && S.timer.team === S.d.team,
  subTime = (d, k) => d.items[k].subs.reduce((n, q) => n + logged(d, q), 0);
function timeText(S, k) {
  const d = S.d,
    own = logged(d, k),
    sub = subTime(d, k);
  if (timed(S, k)) return [cut(`${I.clock} ${took(ran(S))}${own ? ` + ${took(own)}` : ' now'}`, 18), G];
  return own || sub ? [cut(took(own + sub) + (sub ? ' in total' : ''), 18), ''] : ['none yet', g_];
}
function readTime(d, t) {
  // 1h 30m yesterday, fixed the cursor
  const m = t.trim().match(/^((?:\d+(?:[.,]\d+)?\s*(?:hours?|hrs?|h|minutes?|mins?|m)(?![a-z])\s*)+)(.*)$/i);
  if (!m) return null;
  const z = m[2].match(/^([0-5]?\d)(?=$|,)/);
  if (z && /^\d+\s*h[a-z]*\s*$/i.test(m[1])) {
    m[1] += `${z[1]}m`;
    m[2] = m[2].slice(z[0].length);
  }
  let n = 0;
  for (const [, v, u] of m[1].matchAll(/(\d+(?:[.,]\d+)?)\s*(h|m)/gi))
    n += parseFloat(v.replace(',', '.')) * (u.toLowerCase() === 'h' ? 60 : 1);
  let rest = m[2].trim().replace(/^[,:]\s*/, ''),
    on = d.today;
  const w = rest.split(/\s+/);
  for (const c of [2, 1]) {
    const q = w.slice(0, c).join(' ').replace(/[,:]$/, '');
    if (!q || w.length < c) continue;
    const p = pastDay(d, q);
    if (p) {
      on = p;
      rest = w
        .slice(c)
        .join(' ')
        .replace(/^[,:]\s*/, '');
      break;
    }
  }
  return { m: Math.round(n), day: on, note: rest };
}
function pastDay(d, t) {
  t = t.toLowerCase();
  if (t === 'today') return d.today;
  if (t === 'tomorrow') return d.today + DAY;
  if (t === 'yesterday') return d.today - DAY;
  const w = /^[a-z]{3,}$/.test(t) ? WD.findIndex((n) => n.toLowerCase().startsWith(t)) : -1;
  if (w >= 0) {
    let q = d.today - DAY;
    while (new Date(q).getUTCDay() !== w) q -= DAY;
    return q;
  }
  if (!/\d/.test(t) || !/[a-z]|-/.test(t)) return 0;
  const p = parseDate(t);
  return !p
    ? 0
    : p > d.today + 180 * DAY
      ? Date.UTC(new Date(p).getUTCFullYear() - 1, new Date(p).getUTCMonth(), new Date(p).getUTCDate())
      : p;
}
const badTime = (d, v) =>
  !v
    ? 'Type it like 1h 30m, or 45m yesterday, with a note after it if you want'
    : !v.m
      ? 'That is no time at all'
      : v.m > 1440
        ? 'A day has only 24 hours. Log each day by itself'
        : v.day > d.today
          ? `${dstr(v.day)} hasn't come yet`
          : '';
function logTime(S, k, v, old) {
  const n = S.org.cn++;
  change(S, (d) => {
    const it = d.items[k],
      row = { n: old ? old.n : n, who: 'you', m: v.m, day: v.day, note: v.note };
    it.log = old ? it.log.map((q) => (q.n === old.n ? row : q)) : [...(it.log || []), row];
    it.log.sort((a, b) => a.day - b.day);
    return `${old ? 'Changed it to' : 'Logged'} ${took(v.m)}${old ? '' : ` on ${k}`}${v.day === d.today ? '' : `, ${dstr(v.day)}`}. ${k} has ${took(logged(d, k))} now${S.org.jira ? ', in Jira too' : ''}`;
  });
}
function timePrompt(S, k, old) {
  prompt(
    S,
    old ? 'Change it to' : `Time on ${k}`,
    (t) => {
      const v = readTime(S.d, t),
        bad = badTime(S.d, v);
      if (bad) {
        S.toast = bad;
        return;
      }
      logTime(S, k, v, old);
    },
    {
      text: old
        ? `${took(old.m)}${old.day === S.d.today ? '' : ` ${dstr(old.day)}`}${old.note ? `, ${old.note}` : ''}`
        : '',
      max: 100,
      note: '1h 30m, 45m yesterday, 2h fixed the cursor',
      need: 'Type how long, or esc to go back',
    },
  );
}
function stopTimer(S, then) {
  // the time can be corrected before it is logged. More than ten hours is a forgotten timer, so then it has to be typed
  const { k, team } = S.timer,
    m = ran(S),
    long = m > LONG,
    d = dataOf(S, team);
  if (!d || !d.items[k]) {
    S.timer = null;
    S.toast = `${k} is gone, so its timer stopped`;
    return then && then();
  }
  prompt(
    S,
    `Time on ${k}`,
    (t) => {
      if (!t.trim()) {
        S.timer = null;
        S.toast = `Stopped. Nothing is logged on ${k}`;
        return then && then();
      }
      const v = readTime(S.d, t),
        bad = badTime(S.d, v);
      if (bad) {
        S.toast = `${bad}. The timer still runs`;
        return;
      }
      S.timer = null;
      if (d === S.d) logTime(S, k, v);
      else {
        const it = d.items[k];
        it.log = [...(it.log || []), { n: S.org.cn++, who: 'you', m: v.m, day: v.day, note: v.note }];
        S.toast = `Logged ${took(v.m)} on ${k} in ${team}`;
      }
      if (then) then();
    },
    {
      text: long ? '' : took(Math.max(1, m)),
      max: 100,
      empty: 1,
      note: long ? `it ran for ${took(m)}. How long was it really?` : 'enter logs it, empty throws it away',
    },
  );
}
const running = (d, k) => !!d.items[k] && !!placeOf(d, k) && !isDone(d, k);
function endTimer(S) {
  // its item is finished, closed or sent: the time goes on it now
  const t = S.toast,
    k = S.timer.k;
  if (ran(S)) {
    stopTimer(S);
    if (S.ov.at(-1).t === 'prompt') S.toast = t;
  } else {
    S.timer = null;
    S.toast = `${t}${/[.?!]$/.test(t) ? '' : '.'} The timer on ${k} stopped`;
  }
}
function timer(S, k) {
  // T: start, or stop
  const go = () => {
    S.timer = { k, team: S.d.team, from: Date.now() };
    S.toast = `The timer runs on ${k}. It keeps counting when you close Lazyagile. T stops it`;
  };
  if (S.off) {
    S.toast = NO_LINE;
    return;
  }
  if (!S.timer) return go();
  if (timed(S, k)) return stopTimer(S);
  const was = S.timer,
    m = ran(S);
  if (m > LONG || was.team !== S.d.team || !S.d.items[was.k])
    return stopTimer(S, () => {
      const t = S.toast;
      go();
      S.toast = `${t}. The timer runs on ${k} now`;
    });
  if (m) logTime(S, was.k, { m, day: S.d.today, note: '' });
  go();
  S.toast = `${m ? `Logged ${took(m)} on ${was.k}. ` : ''}The timer runs on ${k} now`;
}
function timeKey(S, o, key) {
  // W: everything logged on an item
  const l = S.d.items[o.k].log || [],
    q = l[(o.i = Math.max(0, Math.min(o.i, l.length - 1)))];
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'a') timePrompt(S, o.k);
  else if (key === 'T') timer(S, o.k);
  else if (key === 'u') undo(S);
  else if (key === 'U') redo(S);
  else if (key !== 'Enter' && key !== 'x') return false;
  else if (!q) {
    if (key === 'Enter') timePrompt(S, o.k);
    else S.toast = 'Nothing is logged yet';
  } else if (q.who !== 'you') S.toast = `${q.who} logged this, so only ${q.who} can change it`;
  else if (key === 'Enter') timePrompt(S, o.k, q);
  else
    change(S, (d) => {
      const it = d.items[o.k];
      it.log = it.log.filter((z) => z.n !== q.n);
      if (!it.log.length) delete it.log;
      return `Took ${took(q.m)} away`;
    });
  return true;
}
function hoursPrompt(S, ks, end) {
  prompt(
    S,
    `Estimate for ${ks.length > 1 ? plural(ks.length, 'item') : ks[0]}`,
    (t) => {
      const v = /^(none|no|0)$/i.test(t.trim())
        ? { m: 0 }
        : readTime(S.d, /^\d+$/.test(t.trim()) ? `${t}h` : t.replace(/(\d+)\s*d(ays?)?\b/i, (q, n) => `${n * 8}h`));
      if (!v || v.note) {
        S.toast = 'Type it like 6h or 2d. A day is 8 hours';
        return;
      }
      const n = Math.round(v.m / 30) / 2;
      change(S, (d) => {
        for (const k of ks) d.items[k].pts = n || null;
        return `${ks.length > 1 ? plural(ks.length, 'item') : ks[0]} ${ks.length > 1 ? 'have' : 'has'} ${n ? `an estimate of ${n}h${ks.length > 1 ? ' each' : ''}` : 'no estimate'}`;
      });
      if (ks.length === 1) goTo(S, ks[0]);
      if (end) end();
    },
    { note: 'this board counts hours: 6h, 2d or none', need: 'Type hours, or esc to go back', max: 20 },
  );
}
function duePrompt(S, ks, end) {
  const one = ks.length === 1 && S.d.items[ks[0]],
    name = one ? ks[0] : plural(ks.length, 'item');
  prompt(
    S,
    `Due date for ${name}`,
    (t) => {
      if (!t) {
        S.toast = 'Nothing changed';
        return;
      }
      const none = /^(none|no|-)$/i.test(t),
        due = none ? 0 : readDay(S.d, t);
      if (!none && !due) {
        S.toast = `Can't read "${cut(t, 20)}" as a date. Try 4 Jan, friday or tomorrow`;
        return;
      }
      if (due && due < S.d.today) {
        S.toast = `${dstr(due)} has passed already`;
        return;
      }
      change(S, (d) => {
        for (const k of ks)
          if (due) d.items[k].due = due;
          else delete d.items[k].due;
        return none
          ? `${name} ${ks.length > 1 ? 'have' : 'has'} no due date now`
          : `${name} ${ks.length > 1 ? 'are' : 'is'} due ${one ? dueWord(d, one.due === due ? one : { due }) : dstr(due)}${one ? dueLate(d, ks[0]) : ''}`;
      });
      if (one) goTo(S, ks[0]);
      if (end) end();
    },
    { note: `4 Jan, friday, tomorrow${one && !one.due ? '' : ', or none'}`, empty: 1, max: 20 },
  );
}
const SEV = { critical: R, high: Y, medium: B, low: g_ };
// ---- what a team can set, and who may do that ---
const hours = (d) => (d.org && d.org.jira && d.team === 'web' ? 1 : 0),
  setOf = (d) => ({
    weeks: 2,
    points: [1, 2, 3, 5, 8],
    ...d.set,
    caps: {
      ...(d.team === 'platform' ? (d.org.jira ? { prog: 2, review: 4 } : { prog: 4 }) : {}),
      ...(d.set || {}).caps,
    },
    days: { critical: 7, high: 30, medium: 90, low: 0, ...(d.set || {}).days },
  });
const ROLES = {
  admin: ['Admin', 'also changes settings, people and roles'],
  member: ['Member', 'plans and changes all work'],
  reader: ['Reader', 'reads and comments, gets no work'],
};
const roleOf = (d, n) =>
    (d.roles || {})[n] ||
    (({ platform: ['you', 'Jonas'], web: ['Lea', 'Mira'], acme: ['you', 'Jonas'] }[d.team] || ['you']).includes(n) &&
      'admin') ||
    'member',
  admins = (d) => tm(d).people.filter((n) => roleOf(d, n) === 'admin'),
  workers = (d) => tm(d).people.filter((n) => roleOf(d, n) !== 'reader');
const dueOf = (d, left) =>
  left <= 0
    ? 'today'
    : left === 1
      ? 'tomorrow'
      : left <= 30
        ? `${left} days`
        : ((t) => `${MON[t.getUTCMonth()]} ${t.getUTCDate()}`)(new Date(TODAY + left * DAY));
const GROUPS = [
  ['review', 'Waiting for a reviewer', Y],
  ['author', 'Waiting for the author', B],
  ['ready', 'Ready to merge', G],
];
const TABS = ['Home', 'Board', 'Backlog', 'Epics', 'Issues', 'Dev'],
  VIEWS = ['Overview', 'Pull requests', 'Repositories', 'Vulnerabilities', 'Deployments'],
  scans = (org) => org.git === 'GitHub',
  ships = (org) => org.git !== 'Forgejo',
  viewsOf = (org) => [0, 1, 2, ...(scans(org) ? [3] : []), ...(ships(org) ? [4] : [])]; // GitLab lists vulnerabilities on its Ultimate plan only. Forgejo has neither vulnerabilities nor deployments, only releases

function start(over = {}) {
  const org = newOrg();
  return {
    org,
    d: Object.assign(sample(), { org }),
    files: { ...FILES },
    tab: 0,
    view: 0,
    pane: [0, 1, 0, 0, 0, 0],
    cur: {},
    ov: [],
    sel: [],
    filter: null,
    teams: {},
    timer: null,
    undo: [],
    redo: [],
    toast: '',
    wall: '',
    pend: '',
    focus: true,
    off: 0,
    tell: 'all',
    plays: 0,
    bubble: null,
    ...over,
  };
}

// ---- what the numbers mean --------------------------------------------------------------------
const pts = (d, ks) => ks.reduce((n, k) => n + (d.items[k].pts || 0), 0);
const placeOf = (d, k) => {
  const it = d.items[k];
  if (it && it.parent) return placeOf(d, it.parent) && d.items[it.parent].subs.includes(k) ? it.st : undefined;
  return lists(d).find((l) => d[l].includes(k));
};
const isDone = (d, k) => ['done', 'old'].includes(placeOf(d, k)),
  epicOf = (d, k) => d.items[d.items[k].parent || k].epic,
  subsDone = (d, k) => d.items[k].subs.filter((q) => d.items[q].st === 'done').length;
// a sprint's usual size: the average of the last three, for two weeks
const pace = (d) => {
    const l = d.past.slice(-3);
    return l.length ? Math.round(l.reduce((n, p) => n + (p.done * 2) / p.weeks, 0) / l.length) : 20;
  },
  cap = (d, weeks) => Math.round((pace(d) * weeks) / 2);
// sprint number i from now: 0 is running, then the planned ones, then ones nobody has made yet
// A sprint has its own start and end, or its own start and length, or only a length and then it follows the one before it.
// When an earlier sprint takes longer, the ones after it move along and keep their length.
function seq(d, i) {
  const w = d.now,
    len = (p) => p.days || p.weeks * 5,
    fresh = w.idle && !d.past.length;
  let no = w.no,
    p = null,
    start = w.start,
    end = w.end || endBy(w.start, len(w));
  for (let j = 1; j <= i; j++) {
    const free = j === 1 && w.idle ? d.today : nextWork(end),
      first = fresh && j === 1 ? (isWork(d.today) ? d.today : nextWork(d.today)) : Math.max(nextWork(end), free);
    p = d.plans[j - 1];
    no = p ? p.no : no + 1;
    start = p && p.start ? Math.max(p.start, free) : first;
    end =
      p && p.end
        ? start === p.start
          ? p.end
          : endBy(start, workdays(p.start, p.end))
        : endBy(start, len(p || { weeks: setOf(d).weeks }));
  }
  const days = workdays(start, end);
  return { i, no, p, start, end, days, weeks: days / 5 };
}
const span = (q) => `${dstr(q.start)} to ${dstr(q.end)}`,
  nextNo = (d) => (d.plans.length ? d.plans[d.plans.length - 1].no : d.now.no) + 1;
const freeIn = (d, i) => {
  const q = seq(d, i);
  return cap(d, q.weeks) - (q.p ? pts(d, d[q.p.id]) : 0) - (i === 1 ? sprint(d).carry : 0);
};
function sprint(d) {
  const all = NOW.map((l) => pts(d, d[l])),
    total = all.reduce((a, b) => a + b, 0),
    days = seq(d, 0).days,
    el = (d.now.day - 1) / days,
    behind = Math.round(total * el) - all[3],
    carry = Math.max(0, behind);
  return { total, behind, carry, days, el, by: all };
}
const paceText = (n) =>
  n > 0 ? [`${plural(n, 'point')} behind`, R, 1] : n < 0 ? [`${plural(-n, 'point')} ahead`, G, 1] : ['on pace', G, 1];
const freeText = (n) => (n < 0 ? [`${plural(-n, 'point')} too many`, R, 1] : [`${plural(n, 'point')} free`, G, 1]);
function cuts(d) {
  // the backlog, cut where each future sprint fills up at the usual pace
  let i = Math.min(2, d.plans.length + 1),
    n = 0;
  const size = () => cap(d, seq(d, i).weeks),
    left = () => (i > d.plans.length ? size() : size() - pts(d, d[d.plans[i - 1].id])),
    out = [];
  for (const k of d.backlog) {
    const p = d.items[k].pts;
    if (p == null) continue;
    while (n + p > left() && (n > 0 || left() < size())) {
      i++;
      n = 0;
    }
    if (!out.length || out[out.length - 1].i !== i) out.push({ i, no: seq(d, i).no, ks: [] });
    out[out.length - 1].ks.push(k);
    n += p;
  }
  return { sprints: out, last: i, bare: d.backlog.filter((k) => d.items[k].pts == null) };
}
function endsIn(d) {
  const m = {};
  for (const l of ['todo', 'prog', 'review']) for (const k of d[l]) m[k] = 0;
  for (const l of runs(d)) for (const k of d[l]) m[k] = 0;
  d.plans.forEach((p, i) =>
    d[p.id].forEach((k) => {
      m[k] = i + 1;
    }),
  );
  const c = cuts(d);
  c.sprints.forEach((s) =>
    s.ks.forEach((k) => {
      m[k] = s.i;
    }),
  );
  for (const k of c.bare) m[k] = c.last;
  return m;
}
const endOf = (d, i) => seq(d, i).end;
function epic(d, e) {
  const m = endsIn(d),
    mine = Object.keys(d.items).filter((k) => d.items[k].epic === e.n && placeOf(d, k)),
    order = ['review', 'prog', 'todo', ...runs(d), ...d.plans.map((p) => p.id), 'backlog'];
  const left = order.flatMap((l) => d[l].filter((k) => d.items[k].epic === e.n)),
    fin = mine.length - left.length;
  const last = left.length ? Math.max(...left.map((k) => m[k])) : 0,
    end = endOf(d, last),
    empty = !mine.length && !e.base && !e.other,
    over = e.goal && !empty ? Math.round((end - e.goal) / DAY) : 0;
  return {
    empty,
    left,
    done: e.base + fin,
    total: e.base + mine.length + (e.other || 0),
    pts: pts(d, left),
    end,
    over,
    weeks: Math.ceil(over / 7),
    m,
  };
}
// Why an epic is late: what ends after its date and what is blocked. Only facts: moving things is for people to think about, so nothing here suggests it
function lateBy(d, e) {
  const s = epic(d, e);
  return s.over <= 0
    ? null
    : {
        after: s.left.filter((k) => endOf(d, s.m[k]) > e.goal),
        stuck: s.left.filter((k) => blocked(d, k)),
        end: (k) => endOf(d, s.m[k]),
      };
}
const lateWord = (s) =>
  s.over % 7
    ? `, ${plural(s.over, 'day')} after its date.`
    : s.over === 7
      ? ', a week after its date.'
      : `, ${s.over / 7} weeks after its date.`;
const waitsOn = (d, k) => (d.items[k].waits || []).filter((q) => placeOf(d, q) && !isDone(d, q)),
  far = (d, k) => d.items[k].far || [],
  allWaits = (d, k) => [...waitsOn(d, k), ...far(d, k).map((f) => f.id)],
  blockedBy = (d, k) => allWaits(d, k)[0] || ''; // far: items of other teams that it waits for
const reaches = (d, a, b, seen = new Set()) =>
    a === b || (!seen.has(a) && !!seen.add(a) && waitsOn(d, a).some((q) => reaches(d, q, b, seen))),
  unwait = (it, k) => {
    it.waits = (it.waits || []).filter((q) => q !== k);
    if (!it.waits.length) delete it.waits;
  };
const closedAt = (d, k) => d.closed.find((c) => c.k && (c.k === k || c.k === (d.items[k] || {}).parent)),
  placeText = (d, k) => {
    const p = spot(d, k);
    return p ? place(d, p) : ['Closed', g_];
  },
  findEpic = (d, n) => d.epics.find((e) => e.n === n) || d.eold.find((e) => e.n === n),
  oldEpic = (d, n) => d.eold.some((e) => e.n === n);
// links between items, the ones Jira has too. One item keeps the link, the other shows it the other way around. Only an open "blocked by" is red; done, it stays as a plain link
const REL = {
  block: ['blocked by', 'blocks'],
  relate: ['relates to', 'relates to'],
  dup: ['duplicates', 'duplicated by'],
  clone: ['clones', 'cloned by'],
  test: ['tests', 'tested by'],
};
function rels(S, k) {
  const d = S.d,
    l = [],
    add = (t, id, v, more = {}) => {
      if (!l.some((q) => q.id === id && q.t === t))
        l.push({ t, id, title: (d.items[id] || v || {}).title || '', team: (v || {}).team || '', ...more });
    },
    own = d.items[k];
  if (!isDone(d, k)) {
    for (const q of waitsOn(d, k)) add('blocked by', q, 0, { red: 1 });
    for (const f of far(d, k)) add('blocked by', f.id, f, { red: 1 });
  }
  for (const q of holdsUp(d, k)) add('blocks', q);
  for (const [t, q] of Object.entries(S.teams))
    if (t !== d.team)
      for (const z in q.d.items)
        if (
          (q.d.items[z].far || []).some((f) => !f.l && (f.id === k || (f.id === own.orig && f.team === d.team))) &&
          placeOf(q.d, z) &&
          !isDone(q.d, z)
        )
          add('blocks', z, { title: q.d.items[z].title, team: t }, { theirs: 1 });
  for (const v of own.links || []) add(REL[v.r][v.inv ? 1 : 0], v.id, v, { v });
  for (const q in d.items)
    for (const v of d.items[q].links || []) if (v.id === k) add(REL[v.r][v.inv ? 0 : 1], q, 0, { v, at: q });
  return l;
}
const relText = (S, v) =>
  v.team
    ? `${S.org.jira ? 'board' : 'team'} ${v.team}`
    : S.d.items[v.id]
      ? placeOf(S.d, v.id)
        ? place(S.d, spot(S.d, v.id))[0]
        : 'Closed'
      : '';
const blocked = (d, k) => !isDone(d, k) && !!(it_(d, k).stuck || blockedBy(d, k)),
  it_ = (d, k) => d.items[k];
const whyBlocked = (d, k) =>
  blockedBy(d, k)
    ? `blocked by ${[...waitsOn(d, k), ...far(d, k).map((f) => `${f.id} of team ${f.team}`)].join(' and ')}`
    : it_(d, k).stuck;
const holdsUp = (d, k) =>
  Object.keys(d.items).filter((q) => placeOf(d, q) && blocked(d, q) && waitsOn(d, q).includes(k));
const prsOf = (d, k) => d.prs.filter((p) => p.item === k);
const brOf = (d, k) => d.items[k].br || [],
  reposOf = (d, k) => [...new Set([...brOf(d, k), ...prsOf(d, k)].map((q) => q.repo))]; // where an item has branches or pull requests
const openBr = (d, k) => brOf(d, k).filter((b) => !b.merged && !d.prs.some((p) => p.item === k && p.repo === b.repo)); // branches without a pull request yet
const firstPr = (d, k) => {
  const n = reposOf(d, k);
  return prsOf(d, k).sort((a, b) => n.indexOf(a.repo) - n.indexOf(b.repo));
};
const prName = (p) => `${p.repo} #${p.n}`;
const prState = (p) =>
  p.group === 'ready'
    ? ['approved', G, 'ok']
    : p.group === 'review'
      ? p.who
        ? ['needs review', Y, 'eye']
        : ['no reviewer', R, 'eye']
      : p.note === 'running'
        ? ['checks running', Y, 'running']
        : p.note === 'changes'
          ? ['needs changes', Y, 'eye']
          : p.note === 'checks'
            ? ['checks failed', R, 'fail']
            : ['conflicts', R, 'fail'];
const prWait = (p) => (p.group === 'author' ? `${p.who}, ${p.note}` : p.who || 'no reviewer');
const fixText = (v) =>
  v.on
    ? [/-\d+$/.test(v.on) ? `see ${v.on}` : `${v.on === 'you' ? 'you are' : `${v.on} is`} on it`, B]
    : v.ready === v.repos.length
      ? [`${v.ready} ${v.ready > 1 ? 'fixes' : 'fix'} ready`, G]
      : v.ready
        ? [`${v.ready} of ${v.repos.length} ready`, Y]
        : v.failing
          ? ['checks failed', R]
          : ['no fix yet', v.sev === 'high' ? R : g_];
const sortOf = (f) => (f.by === 'none' ? f.v : f.by),
  sameF = (a) => (b) => a.by === b.by && a.v === b.v,
  fits = (l, ok) => !l || [...new Set(l.map(sortOf))].every((by) => l.filter((f) => sortOf(f) === by).some(ok)); // "you or Mira", but "you and blocked"
const follows = (d, k) => !!(d.follow || {})[k];
const passes = (S, k) => {
  const d = S.d,
    it = d.items[k];
  return fits(S.filter, (f) =>
    f.by === 'none'
      ? f.v === 'who'
        ? !it.who
        : f.v === 'epic'
          ? !epicOf(d, k)
          : !reposOf(d, k).length
      : f.by === 'blocked'
        ? blocked(d, k)
        : f.by === 'due'
          ? !!it.due && !isDone(d, k) && dueIn(d, it) <= 7
          : f.by === 'pri'
            ? prioOf(it) < 3
            : f.by === 'kind'
              ? it.kind === f.v
              : f.by === 'fol'
                ? follows(d, k)
                : f.by === 'label'
                  ? (it.labels || []).includes(f.v)
                  : f.by === 'who'
                    ? it.who === f.v
                    : f.by === 'repo'
                      ? reposOf(d, k).includes(f.v)
                      : epicOf(d, k) === f.v,
  );
};
const passesNew = (S, n) =>
  fits(S.filter, (f) =>
    f.by === 'repo'
      ? n.repo === f.v
      : f.by === 'who'
        ? n.from === f.v
        : f.by === 'kind'
          ? n.kind === f.v
          : f.by === 'pri'
            ? prioOf(n) < 3
            : f.by === 'none' && f.v !== 'repo',
  ); // the Inbox
const oneFilter = (f) =>
  f.by === 'none'
    ? `only items with no ${{ who: 'person', epic: 'epic', repo: 'repository' }[f.v]}`
    : f.by === 'blocked'
      ? 'only blocked items'
      : f.by === 'due'
        ? 'only what is late or due in a week'
        : f.by === 'pri'
          ? 'only high and highest priority'
          : f.by === 'kind'
            ? `only ${f.v}s`
            : f.by === 'fol'
              ? 'only what you follow'
              : f.by === 'label'
                ? `only the label ${f.v}`
                : f.by === 'who'
                  ? `only ${f.v === 'you' ? 'your' : f.v + "'s"} items`
                  : f.by === 'repo'
                    ? `only the ${f.v} repository`
                    : `only the epic ${f.v}`;
const wordOf = (f) =>
  f.by === 'none'
    ? `no ${{ who: 'person', epic: 'epic', repo: 'repository' }[f.v]}`
    : { blocked: 'blocked', due: 'due soon', pri: 'high priority', kind: `${f.v}s`, fol: 'followed' }[f.by] ||
      (f.v === 'you' ? 'yours' : f.v);
const filterText = (l) =>
    !l
      ? 'everyone, all repositories, all epics'
      : l.length === 1
        ? oneFilter(l[0])
        : `only ${[...new Set(l.map(sortOf))]
            .map((by) =>
              l
                .filter((f) => sortOf(f) === by)
                .map(wordOf)
                .join(' or '),
            )
            .join(' + ')}`,
  notWho = (S) => {
    const l = (S.filter || []).filter((f) => sortOf(f) !== 'who');
    return l.length ? l : null;
  };

// ---- lists: what the cursor can stand on, per tab and panel ------------------------------------
// Home: my items with their subtasks under them, and my subtasks of other people's items
function mine(S) {
  const d = S.d,
    only = { ...S, filter: notWho(S) },
    ok = (k) => passes(only, k);
  return [...colsOf(d).slice(1, -1), ['todo', 'Up next', '']].map(([p, name, c]) => ({
    name,
    c,
    rows: [
      ...d[base(p)]
        .filter((k) => spot(d, k) === p && d.items[k].who === 'you' && ok(k))
        .flatMap((k) => [
          { k },
          ...d.items[k].subs.map((q, i, a) => ({ k: q, tree: i === a.length - 1 ? '╰ ' : '├ ' })),
        ]),
      ...['todo', 'prog', 'review']
        .flatMap((l) => d[l])
        .filter((k) => d.items[k].who !== 'you')
        .flatMap((k) => d.items[k].subs)
        .filter((q) => d.items[q].who === 'you' && spot(d, q) === p && ok(q))
        .map((k) => ({ k })),
    ],
  }));
}
function column(S, i) {
  const d = S.d,
    id = colsOf(d)[i][0],
    ok = (k) => passes(S, k);
  return d[base(id)]
    .filter((k) => spot(d, k) === id)
    .map((k) => {
      const subs = S.fold ? [] : d.items[k].subs.filter((q) => ok(q) && (id !== 'done' || spot(d, q) !== 'done'));
      return { k, subs, match: ok(k) || d.items[k].subs.some(ok) };
    })
    .filter((c) => c.match);
}
const look = (S) => Math.max(1, Math.min(S.look || 1, side(S.d).length)); // which planned sprint is beside the backlog
function listOf(S, pane = S.pane[S.tab]) {
  const d = S.d,
    ok = (ks) => ks.filter((k) => passes(S, k)),
    item = (k) => ({ t: 'item', k });
  switch (S.tab) {
    case 0:
      return pane === 0
        ? mine(S)
            .flatMap((q) => q.rows)
            .map((q) => item(q.k))
        : pane === 1
          ? needsOf(d).map((n) => ({ t: 'need', n, k: n.key }))
          : d.feed.map((f) => ({ t: 'feed', f, k: (f[3] + f[4]).match(/[A-Z]+-\d+/)?.[0] }));
    case 1:
      return column(S, pane)
        .flatMap((c) => [c.k, ...c.subs])
        .map(item);
    case 2:
      if (pane) return side(d)[pane - 1] ? ok(d[side(d)[pane - 1]]).map(item) : [];
      if (flowing(d)) return ok(d.backlog).map(item);
      {
        const c = cuts(d);
        return ok([...c.sprints.flatMap((q) => q.ks), ...c.bare]).map(item);
      }
    case 3:
      return pane === 0
        ? d.epics.map((e) => ({ t: 'epic', e }))
        : d.epics.length
          ? ok(epic(d, d.epics[at(S, 0)]).left).map(item)
          : [];
    case 4: {
      const bugs = (...ls) =>
        ok(ls.flatMap((l) => d[l]))
          .filter((k) => d.items[k].kind === 'bug')
          .map(item);
      return [
        ...d.news.filter((n) => passesNew(S, n)).map((n) => ({ t: 'new', n })),
        ...d.sent
          .filter((z) => !S.filter || (z.own ? !!d.items[z.id] && passes(S, z.id) : passesNew(S, z.n)))
          .map((z) => ({ t: 'sent', s: z })),
        ...bugs('prog', 'review', 'todo', ...d.plans.map((p) => p.id), 'backlog'),
        ...bugs('done'),
      ];
    }
    default:
      return S.view < 2
        ? [...d.prs.map((p) => ({ t: 'pr', p })), ...(d.bots.length ? [{ t: 'bots' }] : [])]
        : S.view === 2
          ? tm(d).repos.map((r) => ({ t: 'repo', r }))
          : S.view === 3
            ? d.vulns.map((v) => ({ t: 'vuln', v }))
            : deployOrder(d).map((r) => ({ t: 'dep', r }));
  }
}
const deployOrder = (d) => {
  const o = tm(d).order.map((n) => tm(d).repos.find((r) => r.n === n));
  return [...o.filter((r) => d.wait[r.n]), ...o.filter((r) => !d.wait[r.n])];
};
const slot = (S, pane = S.pane[S.tab]) => `${S.tab}.${S.tab === 5 ? Math.max(1, S.view) : pane}`;
const FIRST = { 5.2: 6, 5.4: 2 };
function at(S, pane = S.pane[S.tab]) {
  const n = S.tab === 3 && pane === 0 ? S.d.epics.length : listOf(S, pane).length,
    i = S.cur[slot(S, pane)] ?? FIRST[slot(S, pane)] ?? 0;
  return Math.max(0, Math.min(i, n - 1));
}
const sentOf = (d, z) => (z.own ? { ...d.items[z.id], id: z.id } : z.n),
  histOf = (d, n) => ((n.own ? d.items[n.id].hist : n.hist) || []).filter((h) => !h[4]),
  ago = (a) => (a === 'now' ? 'just now' : `${a} ago`);
const here = (S) => {
  const c = S.ov.findLast((o) => ['card', 'issue', 'epic', 'pr'].includes(o.t));
  return c
    ? c.t === 'pr'
      ? { t: 'pr', p: S.d.prs.find(sameP(c.at)) }
      : c.k
        ? { t: 'item', k: c.k }
        : c.t === 'epic'
          ? { t: 'epic', e: findEpic(S.d, c.n) }
          : c.sent
            ? { t: 'sent', s: S.d.sent.find((z) => z.id === c.id) }
            : { t: 'new', n: S.d.news.find((n) => n.id === c.id) }
    : listOf(S)[at(S)];
};
const goTo = (S, k) => {
  const l = listOf(S),
    find = (q) => l.findIndex((x) => x.k === q),
    itemOfHiddenSubtask = () => (S.tab === 1 && S.d.items[k] ? find(S.d.items[k].parent) : -1),
    i = find(k) < 0 ? itemOfHiddenSubtask() : find(k);
  if (i >= 0) S.cur[slot(S)] = i;
};

// ---- changes ----------------------------------------------------------------------------------

const isMid = (d, k) => !d.now.idle && !flowing(d) && !d.items[k].parent && d.items[k].mid === d.now.no,
  midIn = (d) => NOW.flatMap((l) => d[l]).filter((k) => isMid(d, k)),
  midText = (n, p) => `${plural(n, 'item')}, ${plural(p, 'point')}, came in after the start`;
function midway(d, old) {
  // what came into the running sprint after its start. Something that was in it before and comes back doesn't count
  if (d.now.idle || old.now.idle || d.now.no !== old.now.no || flowing(d) || flowing(old)) return;
  const now = new Set(NOW.flatMap((l) => d[l])),
    was = new Set(NOW.flatMap((l) => old[l]));
  for (const k of now)
    if (!was.has(k)) {
      const it = d.items[k];
      if (it.stay === d.now.no) delete it.stay;
      else it.mid = d.now.no;
    }
  for (const k of was)
    if (!now.has(k) && d.items[k]) {
      const it = d.items[k];
      if (it.mid) delete it.mid;
      else it.stay = d.now.no;
    }
}
function track(d, old) {
  midway(d, old); // every change to an item goes in its history. The fifth value marks lines that other teams don't get
  for (const k in d.items) {
    const a = old.items[k],
      b = d.items[k];
    if (!a) {
      b.made ||= ['You', 'now'];
      continue;
    }
    const l = [],
      add = (t, why = '') => l.push(['You', t, why, 'now', 1]),
      p = spot(d, k),
      was = spot(old, k),
      said = (b.hist || []).length !== (a.hist || []).length;
    if (a.title !== b.title) add('renamed it', `It was "${a.title}"`);
    if (a.kind !== b.kind) add(`made it a ${b.kind}`);
    if (a.pts !== b.pts) add(b.pts ? `set it to ${plural(b.pts, 'point')}` : 'took its points away');
    if (a.who !== b.who) add(b.who === 'you' ? 'took it' : b.who ? `gave it to ${b.who}` : `took it from ${a.who}`);
    if (a.epic !== b.epic) add(b.epic ? `put it in ${b.epic}` : `took it out of ${a.epic}`);
    if (prioOf(a) !== prioOf(b)) add(`set its priority to ${PRIO[prioOf(b)][0]}`);
    if ((a.due || 0) !== (b.due || 0)) add(b.due ? `made it due ${dstr(b.due)}` : 'took its due date away');
    if (a.text !== b.text) add('changed the description');
    const w = JSON.stringify([a.stuck, a.waits, a.far]) !== JSON.stringify([b.stuck, b.waits, b.far]);
    if (w) {
      const x = (q) => [...(q.waits || []), ...(q.far || []).map((f) => f.id)].join(' and ') || q.stuck;
      add(x(b) ? 'marked it as blocked' : 'cleared the block', x(b) || '');
    }
    {
      const has = (q, v) => (q.links || []).some((z) => z.r === v.r && z.id === v.id && z.inv === v.inv),
        t = (v) => `${v.inv && v.r !== 'block' ? 'is ' : ''}${REL[v.r][v.inv ? 1 : 0]} ${v.id}`;
      for (const v of b.links || []) if (!has(a, v) && v.r !== 'block') add('linked it', `It ${t(v)}`);
      for (const v of a.links || []) if (!has(b, v) && v.r !== 'block') add('took a link away', `It was: ${t(v)}`);
    }
    if ((a.log || []).reduce((n, q) => n + q.m, 0) !== (b.log || []).reduce((n, q) => n + q.m, 0)) {
      const by = (b.log || []).reduce((n, q) => n + q.m, 0) - (a.log || []).reduce((n, q) => n + q.m, 0);
      add(by > 0 ? `logged ${took(by)}` : `took ${took(-by)} off the time`);
    }
    for (const q of b.br || []) if (!(a.br || []).some((z) => z.repo === q.repo)) add(`linked a branch in ${q.repo}`);
    if (p !== was && !said) {
      const c = closedAt(d, k);
      if (p) add(was ? `moved it to ${toText(d, p)}` : `reopened it, in ${toText(d, p)}`);
      else if (c) add('closed it', c.why);
    }
    if (l.length) b.hist = [...(b.hist || []), ...l].slice(-80);
  }
}
// Needs you empties itself: an item you were given stays until you start it or pass it on, a denied one until it leaves the Inbox
const stillNeeds = (d, n) => {
  const it = d.items[n.key];
  if (n.ic === 'pr') return d.prs.some((p) => sameP(n.pr)(p) && prState(p)[0] === n.st);
  if (n.nudge) return d.prs.some((p) => sameP(n.nudge)(p) && p.who === 'you' && prState(p)[0] === n.st);
  if (n.folk) return true;
  if (n.fol) return follows(d, n.key);
  if (n.ic === 'gone') return n.ks.some((k) => placeOf(d, k) && !isDone(d, k) && !d.items[k].who);
  if (n.ic === 'fail') return d.news.some((q) => q.id === n.key && q.back);
  if (n.ic === 'block') return !!placeOf(d, n.key) && waitsOn(d, n.key).some((q) => n.a.includes(q));
  return n.ic !== 'user' && n.ic !== 'ok'
    ? true
    : !!it &&
        it.who === 'you' &&
        !!placeOf(d, n.key) &&
        !(n.ic === 'ok' ? ['review', 'done', 'old'] : ['prog', 'review', 'done', 'old']).includes(placeOf(d, n.key));
};
const dueNeeds = (d) =>
  Object.keys(d.items)
    .filter((k) => {
      const it = d.items[k];
      return (
        it.due &&
        it.who === 'you' &&
        placeOf(d, k) &&
        !isDone(d, k) &&
        dueIn(d, it) <= 1 &&
        (d.hush || {})[k] !== hushOf(d, it)
      );
    })
    .sort((a, b) => d.items[a].due - d.items[b].due)
    .map((k) => {
      const it = d.items[k],
        n = dueIn(d, it);
      return {
        ic: 'cal',
        c: n < 0 ? R : Y,
        a: n < 0 ? `${k} is late, it was due ${dstr(it.due)}` : `${k} is due ${dueWord(d, it)}`,
        b: it.title,
        t: '',
        key: k,
        due: 1,
      };
    });
const hushOf = (d, it) => `${it.due} ${dueIn(d, it) < 0 ? 'late' : 'soon'}`,
  needsOf = (d) => [...dueNeeds(d), ...d.needs]; // cleared, a date comes back once: when it has passed
function change(S, f) {
  const before = JSON.stringify(S.d);
  const say = f(S.d);
  if (say === false) return;
  for (const k in S.d.follow || {})
    if (!S.d.items[k] || S.d.items[k].who === 'you' || S.d.sent.some((z) => z.id === k)) {
      S.d.follow = { ...S.d.follow };
      delete S.d.follow[k];
    }
  S.d.needs = S.d.needs.filter((n) => stillNeeds(S.d, n));
  track(S.d, JSON.parse(before));
  S.undo.push(before);
  if (S.undo.length > 100) S.undo.shift();
  S.redo = [];
  S.toast = say || '';
}
function log(d, ic, c, who, what) {
  const m = 5 + d.clock++;
  d.feed.unshift([`14:${String(m % 60).padStart(2, '0')}`, ic, c, who, what]);
  d.feed.length = Math.min(d.feed.length, 100);
}
function put(d, k, to, first) {
  if (to && NOW.includes(base(to)) && base(to) !== 'done' && isDone(d, k))
    for (const [q, z] of Object.entries(d.items))
      if (
        (z.links || []).some((v) => v.r === 'block' && !v.inv && v.id === k) &&
        placeOf(d, q) &&
        !isDone(d, q) &&
        !reaches(d, k, q)
      ) {
        z.links = z.links.filter((v) => v.r !== 'block' || v.id !== k);
        if (!z.links.length) delete z.links;
        z.waits = [...(z.waits || []), k];
      }
  const it = d.items[k],
    col = (to || '').split(':')[1];
  to = to && base(to);
  delete it.col;
  delete it.at;
  if (col) it.col = col;
  if (it.parent) {
    const up = d.items[it.parent];
    if (!to) up.subs = up.subs.filter((q) => q !== k);
    else if (NOW.includes(to)) it.st = to;
    return;
  } // a subtask has a status; its item decides the sprint
  for (const l of lists(d)) {
    const i = d[l].indexOf(k);
    if (i >= 0) d[l].splice(i, 1);
  }
  if (to) first ? d[to].unshift(k) : d[to].push(k);
}
function finish(d, k) {
  // what waited for k can go on, unless something else holds it up too
  delete d.items[k].waits;
  delete d.items[k].stuck;
  delete d.items[k].far;
  const free = Object.keys(d.items)
    .filter((q) => (d.items[q].waits || []).includes(k))
    .filter((q) => {
      unwait(d.items[q], k);
      if (isDone(d, k)) d.items[q].links = [...(d.items[q].links || []), { r: 'block', id: k }];
      return !d.items[q].waits && !d.items[q].stuck && !d.items[q].far;
    });
  for (const q of free) if (placeOf(d, q)) log(d, 'ok', G, q, ' is no longer blocked');
  d.needs = d.needs.filter((n) => n.ic !== 'block' || !free.includes(n.key));
  const l = free.filter((q) => placeOf(d, q));
  return l.length ? `. ${l.join(', ')} ${l.length > 1 ? 'are' : 'is'} no longer blocked` : '';
}
const TO = {
    todo: 'to do',
    prog: 'in progress',
    review: 'in review',
    done: 'done',
    backlog: 'the backlog',
    old: 'done',
    'review:test': 'in testing',
    'review:ship': 'ready to ship',
  },
  toText = (d, l) => TO[l] || place(d, l)[0];
// Jira has rules of its own for which moves are allowed. In this sample an item can't skip Testing on its way to Done
const refused = (d, k, to) =>
  !!d.org.jira && to === 'done' && !d.items[k].parent && !['review:test', 'review:ship'].includes(spot(d, k));
// how much may be in a column at once. Going over is allowed, but it shows. Subtasks don't count
const capOf = (d, l) => setOf(d).caps[l] || 0,
  inCol = (d, l) => (d[base(l)] || []).filter((k) => spot(d, k) === l).length,
  over = (d, l) =>
    isNow(l) && l !== 'done' && capOf(d, l) && inCol(d, l) > capOf(d, l)
      ? `. That makes ${inCol(d, l)} there, and the limit is ${capOf(d, l)}`
      : '',
  capText = (d) =>
    colsOf(d)
      .filter(([l]) => capOf(d, l))
      .map(([l, n]) => `${n} ${capOf(d, l)}`)
      .join(', ') || 'no limits';
function move(S, k, to, first = true, note = '') {
  if (!note && wantsNote(S, k, to)) return askNote(S, [k], (t) => move(S, k, to, first, t));
  if (refused(S.d, k, to) && spot(S.d, k) !== to) {
    S.toast = `Jira doesn't let ${k} go from ${placeText(S.d, k)[0]} to Done. The rules of your board there decide that`;
    return;
  }
  change(S, (d) => {
    if (spot(d, k) === to) return false;
    put(d, k, to, first);
    if (note) d.items[k].extra = { ...d.items[k].extra, [NOTE]: note };
    if (to === 'prog' && !d.items[k].who) d.items[k].who = 'you';
    log(
      d,
      to === 'done' ? 'ok' : base(to) === 'review' ? 'eye' : 'run',
      to === 'done' ? G : base(to) === 'review' ? Y : M,
      'You',
      to === 'done' ? ` finished ${k}` : ` moved ${k} to ${toText(d, to).replace(/^(the|to) /, '')}`,
    );
    const open = prsOf(d, k).length,
      freed = to === 'done' ? finish(d, k) : '';
    const up = d.items[k].parent,
      n = d.items[k].subs.length - subsDone(d, k),
      more =
        to !== 'done'
          ? ''
          : up
            ? subsDone(d, up) === d.items[up].subs.length && !isDone(d, up)
              ? `. Every subtask of ${up} is done`
              : ''
            : n
              ? `, but ${plural(n, 'subtask')} ${n > 1 ? 'are' : 'is'} not`
              : '';
    return `${k} is ${isNow(to) ? 'now ' : 'now in '}${toText(d, to)}${more}${to === 'done' && open ? `, ${more.startsWith(', but') ? 'and' : 'but'} ${open} of its pull requests ${open > 1 ? 'are' : 'is'} still open` : ''}${freed}${up ? '' : over(d, to)}`;
  });
  goTo(S, k);
}
function newKey(d) {
  return `${tm(d).key}-${d.no++}`;
}
function unfar(it, id) {
  it.far = (it.far || []).filter((f) => f.id !== id);
  if (!it.far.length) delete it.far;
}
function unstick(d, k) {
  for (const it of Object.values(d.items))
    if ((it.far || []).some((f) => f.id === k)) {
      unfar(it, k);
      it.waits = [...(it.waits || []), k];
    }
} // it is ours again, so wait for the item itself
function farDone(d, k, f, how = 'finished') {
  // another team is done with something that one of our items waited for
  const it = d.items[k];
  unfar(it, f.id);
  if (!placeOf(d, k) || isDone(d, k)) return '';
  const free = !blocked(d, k);
  log(d, 'ok', G, `Team ${f.team}`, ` ${how} ${f.id}`);
  if (free) {
    log(d, 'ok', G, k, ' is no longer blocked');
    d.needs = d.needs.filter((n) => n.ic !== 'block' || n.key !== k);
    if (it.who === 'you')
      d.needs.unshift({
        ic: 'ok',
        c: G,
        a: `Team ${f.team} ${how} ${f.id}`,
        b: `${k} can go on: ${it.title}`,
        t: 'now',
        key: k,
      });
  }
  return `Team ${f.team} ${how} ${f.id}. ${k} is ${free ? 'no longer blocked' : `still ${whyBlocked(d, k)}`}`;
}
const MOBILE = [
    ['MB-47', 'Keep people signed in on the phone'],
    ['MB-49', 'Open invite links in the phone app'],
    ['MB-51', 'Show the board on a phone'],
  ].map(([id, title]) => ({ id, title, team: 'mobile' })),
  SEEN = {};
function farItems(S, t) {
  // open items of other teams that fit the search: a team you opened as it is now, the others as they are in the sample
  const w = t.trim().toLowerCase().split(/\s+/).filter(Boolean),
    d = S.d,
    l = d.sent.filter((z) => z.own).map((z) => ({ id: z.id, title: d.items[z.id].title, team: z.team }));
  if (!w.length || S.org.plain) return [];
  for (const n of [...(S.org.sso ? [] : ['platform', 'web']), ...S.org.made.map((m) => m.n)]) {
    if (n === d.team) continue;
    const q = S.teams[n]
      ? S.teams[n].d
      : n === 'web'
        ? (SEEN.web ||= sampleWeb())
        : n === 'platform'
          ? (SEEN.platform ||= sample())
          : null;
    if (q)
      for (const k in q.items)
        if (!q.items[k].parent && placeOf(q, k) && !isDone(q, k)) l.push({ id: k, title: q.items[k].title, team: n });
  }
  return [...l, ...(S.org.sso ? [] : MOBILE)]
    .filter(
      (f, i, a) =>
        w.every((x) => `${f.id} ${f.title} team ${f.team}`.toLowerCase().includes(x)) &&
        a.findIndex((q) => q.id === f.id) === i,
    )
    .sort((a, b) => (b.id.toLowerCase() === w[0]) - (a.id.toLowerCase() === w[0]));
}
function away(d, name, team, by) {
  const e = d.epics.find((q) => q.n === name);
  if (!e) return;
  e.other = Math.max(0, (e.other || 0) + by);
  if (by > 0) e.teams = [...new Set([...(e.teams || []), team])];
  else if (!e.other) delete e.teams;
}
function take(S, n, to) {
  // an issue from outside becomes one of ours, or one of ours that was denied comes back
  if (n.own) {
    change(S, (d) => {
      const it = d.items[n.id];
      d.news = d.news.filter((x) => x.id !== n.id);
      Object.assign(it, { title: n.title, text: n.text, pri: n.pri, due: n.due, epic: n.epic });
      it.hist = [...(it.hist || []), ['You', 'took it back', '', 'now']];
      put(d, n.id, to, true);
      unstick(d, n.id);
      log(d, 'run', M, 'You', ` took ${n.id} back`);
      return `${n.id} is yours again, in ${to === 'todo' ? hereText(d) : toText(d, to)}`;
    });
    S.ov = S.ov.map((o) => (o.t === 'issue' && o.id === n.id ? { t: 'card', k: n.id, i: 0 } : o));
    return;
  }
  let k;
  change(S, (d) => {
    k = newKey(d);
    d.news = d.news.filter((x) => x.id !== n.id);
    d.items[k] = {
      kind: n.kind === 'idea' ? 'story' : 'bug',
      title: n.title,
      pts: null,
      epic: n.epic || '',
      src: n.repo,
      who: '',
      subs: [],
      from: n.from,
      text: n.text,
      comments: n.comments,
      made: [`Team ${n.from}`, 'now'],
      orig: n.id,
      via: n.via,
      pri: n.pri,
      due: n.due,
      hist: n.hist,
    };
    if (n.via) (d.answers ||= []).push({ id: n.id, to: n.via, took: 1 });
    put(d, k, to, true);
    log(d, n.kind, KIND[n.kind], 'You', ` took ${n.id === k ? k : `${n.id} as ${k}`}`);
    return `${n.id === k ? k : `${n.id} is now ${k}`}, in ${to === 'todo' ? hereText(d) : toText(d, to)}. p gives it points`;
  });
  S.ov = S.ov.map((o) => (o.t === 'issue' && o.id === n.id ? { t: 'card', k, i: 0 } : o));
}
// nothing from before a merge can come back either, because that would bring the pull request back too
const ends_ = (d, k) => (refused(d, k, 'done') ? 'goes to Testing' : 'is done'); // what the last merge does to an item
const final = (S, what) => {
  S.undo = [];
  S.redo = [];
  S.wall = `${what} on GitHub, so that can't be undone`;
};
function merge(S, p) {
  if (p.group !== 'ready') {
    S.toast = `${prName(p)} can't merge yet: ${prState(p)[0]}`;
    return;
  }
  const it_ = S.d.items[p.item],
    ends =
      it_ &&
      placeOf(S.d, p.item) &&
      !isDone(S.d, p.item) &&
      prsOf(S.d, p.item).length === 1 &&
      !openBr(S.d, p.item).some((b) => b.repo !== p.repo);
  menu(
    S,
    `Merge ${prName(p)}?`,
    [['y', 'Yes, merge it', '', '']],
    () => mergeNow(S, p),
    `${ends ? `It is the last one of ${p.item}, which is then ${refused(S.d, p.item, 'done') ? 'in testing' : 'done'}. ` : ''}u can't undo a merge.`,
  );
}
function whileAway(S) {
  // on Jira there is no server that sees a merge, so the next person who opens Lazyagile moves those cards
  if (!S.org.jira) {
    S.toast = 'Your own server sees every merge by itself, also when nobody has Lazyagile open';
    return;
  }
  const d = S.d,
    k = [...d.prog, ...d.review].find((q) => !d.items[q].col && !blocked(d, q) && brOf(d, q).length);
  if (!k) {
    S.toast = 'Nothing was merged while you were away';
    return;
  }
  for (const p of d.prs.filter((q) => q.item === k)) d.wait[p.repo] = (d.wait[p.repo] || 0) + 1;
  d.prs = d.prs.filter((q) => q.item !== k);
  for (const b of d.items[k].br || []) b.merged = true;
  put(d, k, 'review:test', true);
  d.items[k].hist = [
    ...(d.items[k].hist || []),
    ['You', 'moved it to Testing', 'Everything was merged while nobody had Lazyagile open', 'now', 1],
  ];
  log(d, 'merge', G, k, ' was merged, so it is in Testing');
  S.undo = [];
  S.redo = [];
  S.toast = `While nobody had Lazyagile open, the last pull request of ${k} was merged. It is in Testing now`;
}
function mergeNow(S, p) {
  change(S, (d) => {
    d.prs = d.prs.filter((x) => x.n !== p.n || x.repo !== p.repo);
    d.wait[p.repo] = (d.wait[p.repo] || 0) + 1;
    const it = d.items[p.item],
      left = p.item ? prsOf(d, p.item).length : 0;
    if (it) {
      const b = brOf(d, p.item).find((q) => q.repo === p.repo);
      if (b) b.merged = true;
      else it.br = [...(it.br || []), { repo: p.repo, name: '', merged: true }];
    }
    const bare = it ? openBr(d, p.item) : [];
    if (it && placeOf(d, p.item) && !left && !bare.length && refused(d, p.item, 'done')) {
      put(d, p.item, 'review:test', true);
      log(d, 'merge', G, `#${p.n} merged`, `, ${p.item} goes to Testing`);
      return `Merged ${prName(p)}. That was the last one, so ${p.item} is now in testing`;
    }
    if (it && placeOf(d, p.item) && !left && !bare.length && !isDone(d, p.item)) {
      put(d, p.item, d.now.idle && !it.parent ? 'old' : 'done', true);
      log(d, 'merge', G, `#${p.n} merged`, `, ${p.item} is done`);
      return `Merged ${prName(p)}. That was the last one, so ${p.item} is done${finish(d, p.item)}`;
    }
    log(d, 'merge', G, `#${p.n} merged`, ` in ${p.repo}`);
    return `Merged ${prName(p)}${it && left ? `. ${p.item} still has ${plural(left, 'open pull request')}` : bare.length ? `. ${p.item} still has a branch in ${bare[0].repo}` : ''}`;
  });
  final(S, `${prName(p)} is merged`);
}

// ---- keys -------------------------------------------------------------------------------------
const menu = (S, title, opts, act, foot) => S.ov.push({ t: 'menu', title, opts, i: 0, act, foot });
const prompt = (S, label, act, more = {}) => S.ov.push({ t: 'prompt', label, text: '', act, ...more });
const open_ = (d) => (d.now.idle ? 'backlog' : 'todo'); // where new work for now goes
const others = (d) => (d.org.jira ? [] : shown(d.org)).filter((t) => t !== d.team),
  othersText = (d) => (others(d).length > 3 ? `${others(d).length} teams` : others(d).join(', '));
const pickHits = (o) => {
  const w = o.text.trim().toLowerCase();
  const starts = (q) => q.toLowerCase().startsWith(w);
  return [
    ...o.pick.filter((q) => q.toLowerCase().includes(w)).sort((a, b) => starts(b) - starts(a)),
    ...(o.none && 'nobody yet'.includes(w) ? [''] : []),
  ];
};
const picker = (S, label, pick, act, none) => S.ov.push({ t: 'prompt', label, text: '', i: 0, pick, act, none });
function whoMenu(S, title, act, now) {
  // '' is nobody
  const ps = workers(S.d);
  if (ps.length > 9) return picker(S, title, ps, act, 1);
  menu(
    S,
    title,
    [...ps.map((p, i) => [String(i + 1), p, p === now ? 'now' : '', G]), ['0', 'Nobody yet', '', '']],
    (o) => act(ps[o - 1] || ''),
  );
}
function teamMenu(S, id, act, foot) {
  // each team gets the first letter of its name that is still free
  const key = {};
  for (const t of others(S.d).slice(0, 20))
    key[
      [...t.toLowerCase(), ...'abcdefghilmnoprstuvwxyz'].find((c) => /[a-z]/.test(c) && !'jkq'.includes(c) && !key[c])
    ] = t;
  menu(
    S,
    `Send ${id} to`,
    Object.entries(key).map(([k, t]) => [k, `team ${t}`, '', '']),
    (o) => act(key[o]),
    foot,
  );
}
const awayText = (e) => `${e.other} more in team ${(e.teams || ['mobile']).join(' and ')}`,
  reporter = (n) => `Team ${n.from}`;
function send(S, k, team, why = '', n) {
  // k is one of our items, or n an issue from the Inbox that goes on to another team
  change(S, (d) => sendIn(d, k, team, why, n));
}
function sendIn(d, k, team, why = '', n) {
  const own = !n || n.own,
    it = own ? d.items[k] : { ...n },
    was = placeOf(d, k),
    subs = own ? it.subs.length : 0;
  it.hist = [...(it.hist || []), ['You', `sent it to ${team}`, why, 'now']];
  if (n) {
    d.news = d.news.filter((q) => q.id !== k);
    if (n.own) Object.assign(it, { title: n.title, text: n.text, pri: n.pri, due: n.due, epic: n.epic });
    else delete it.back;
  }
  for (const it of Object.values(d.items))
    if ((it.waits || []).includes(k) || (it.far || []).some((f) => f.id === k)) {
      unwait(it, k);
      unfar(it, k);
      it.far = [...(it.far || []), { id: k, title: own ? d.items[k].title : n.title, team }];
    }
  if (own) {
    if (was) put(d, k, null);
    d.needs = d.needs.filter((q) => q.key !== k);
    away(d, it.epic, team, 1);
  }
  d.sent.unshift(
    own ? { id: k, own: 1, team, age: 'now', st: 'wait', was } : { id: k, team, age: 'now', st: 'wait', n: it },
  );
  log(d, 'user', C, 'You', ` sent ${k} to ${team}`);
  return `Sent ${k}${subs ? ` and its ${plural(subs, 'subtask')}` : ''} to team ${team}'s Inbox. u takes it back until they answer`;
}
function callBack(S, z) {
  // the sender changes their mind before the other team has answered
  if (z.st === 'taken') {
    change(S, (d) => {
      d.sent = d.sent.filter((q) => q.id !== z.id);
      return `${z.id} is off your Sent list. Team ${z.team} keeps working on it`;
    });
    return;
  }
  change(S, (d) => {
    d.sent = d.sent.filter((q) => q.id !== z.id);
    log(d, 'run', M, 'You', ` took ${z.id} back`);
    if (!z.own) {
      const n = { ...z.n, hist: [...z.n.hist, ['You', 'took it back', '', 'now']] };
      d.news.unshift(n);
      return `${z.id} is back in your Inbox`;
    }
    const it = d.items[z.id],
      to = lists(d).includes(z.was) && !(d.now.idle && NOW.includes(z.was)) ? z.was : 'backlog';
    it.hist = [...(it.hist || []), ['You', 'took it back', '', 'now']];
    put(d, z.id, to, true);
    unstick(d, z.id);
    away(d, it.epic, z.team, -1);
    return `${z.id} is yours again, in ${to === 'todo' ? hereText(d) : toText(d, to)}`;
  });
}
function settle(d, z, took, why) {
  // the other team has answered
  const it = z.own ? d.items[z.id] : z.n,
    team = `Team ${z.team}`;
  it.hist = [...(it.hist || []), [team, took ? 'took it' : 'denied it', took ? '' : why, 'now']];
  if (took)
    Object.assign(
      d.sent.find((q) => q.id === z.id),
      { st: 'taken', took: 'now' },
    );
  else {
    d.sent = d.sent.filter((q) => q.id !== z.id);
    if (z.own) away(d, it.epic, z.team, -1);
    d.news.unshift({
      ...(z.own
        ? {
            id: z.id,
            own: 1,
            kind: it.kind,
            title: it.title,
            from: z.team,
            pri: it.pri,
            due: it.due,
            epic: it.epic,
            text: it.text,
          }
        : it),
      age: 'now',
      back: { team: z.team, why },
    });
    d.needs.unshift({ ic: 'fail', c: R, a: `${team} denied ${z.id}`, b: cut(why, 60), t: 'now', key: z.id });
  }
  log(d, took ? 'ok' : 'fail', took ? G : R, team, ` ${took ? 'took' : 'denied'} ${z.id}`);
}
function answer(S, z, took) {
  // only in the prototype: plays a team you are not in. What they did can't be undone from here
  if (z.st === 'taken') {
    S.toast = `Team ${z.team} has already taken ${z.id}`;
    return;
  }
  if (yours(S.org).includes(z.team)) {
    S.toast = `You are in team ${z.team} too. S opens it, and there you can answer`;
    return;
  }
  const team = `Team ${z.team}`;
  settle(S.d, z, took, 'We have no room for this before February. Can you do it yourselves?');
  S.undo = [];
  S.redo = [];
  S.wall = `${team} has already ${took ? 'taken' : 'denied'} ${z.id}, so that can't be undone`;
  S.ov = S.ov.filter((o) => o.t !== 'issue');
  if (S.tab === 4) {
    S.cur[slot(S)] = Math.max(
      0,
      listOf(S).findIndex((q) => (took ? q.s : q.n) && (q.s || q.n).id === z.id),
    );
  }
  S.toast = took
    ? `${team} took ${z.id}. Try u now`
    : `${team} denied ${z.id}. It is back in your Inbox with their reason`;
}
// ---- teams ---
function mix(a, b) {
  // two teams share the comments on work that went from one to the other
  const all = {};
  for (const c of [...(a.comments || []), ...(b.comments || [])])
    if (!all[c.n] || (c.v || 0) > (all[c.n].v || 0)) all[c.n] = c;
  const l = Object.values(all).sort((x, y) => x.n - y.n),
    same = (q) => JSON.stringify(q.comments || []) === JSON.stringify(l);
  if (same(a) && same(b)) return false;
  a.comments = JSON.parse(JSON.stringify(l));
  b.comments = JSON.parse(JSON.stringify(l));
  return true;
}
function deliver(all) {
  // what the sample teams sent, took, denied or took back since the last switch
  const hit = new Set();
  for (const a in all)
    for (const b in all)
      if (a !== b) {
        const from = all[a].d,
          to = all[b].d,
          both = () => {
            hit.add(a);
            hit.add(b);
          };
        for (const q of (to.answers || []).filter((x) => x.to === a)) {
          const z = from.sent.find((x) => x.id === q.id && x.st === 'wait');
          if (z) {
            mix(z.own ? from.items[z.id] : z.n, { comments: q.comments });
            settle(from, z, q.took, q.why);
            both();
          }
        }
        to.answers = (to.answers || []).filter((x) => x.to !== a);
        const n = to.news.length;
        to.news = to.news.filter(
          (x) => x.via !== a || x.back || from.sent.some((z) => z.id === x.id && z.st === 'wait' && z.team === b),
        );
        if (to.news.length < n) both();
        for (const z of from.sent)
          if (z.st === 'wait' && z.team === b && !z.given) {
            const it = sentOf(from, z);
            to.news.unshift({
              id: z.id,
              via: a,
              kind: it.kind === 'story' || it.kind === 'task' ? 'idea' : it.kind,
              title: it.title,
              text: it.text,
              pri: it.pri,
              due: it.due,
              from: a,
              age: z.age,
              seen: `sent by team ${a}`,
              comments: it.comments,
              hist: (it.hist || []).filter((h) => !h[4]).map(([w, ...r]) => [w === 'You' ? `Team ${a}` : w, ...r]),
            });
            z.given = 1;
            both();
          }
        for (const z of from.sent)
          if (z.team === b) {
            const x =
              to.news.find((n) => n.id === z.id && n.via === a) ||
              Object.values(to.items).find((q) => q.orig === z.id && q.via === a);
            if (x && mix(z.own ? from.items[z.id] : z.n, x)) both();
          }
      }
  for (const a in all)
    for (const [k, it] of Object.entries(all[a].d.items))
      for (const f of [...(it.far || [])]) {
        // what our items waited for over there
        const o = (all[f.team] || {}).d,
          id =
            o &&
            (Object.keys(o.items).find((q) => o.items[q].orig === f.id && o.items[q].via === a) ||
              (o.items[f.id] ? f.id : ''));
        if (!id || o.sent.some((z) => z.id === id)) continue;
        if (isDone(o, id)) farDone(all[a].d, k, f);
        else if (closedAt(o, id)) farDone(all[a].d, k, f, 'closed');
      }
  for (const a in all)
    for (const b in all)
      if (a !== b)
        for (const [id, it] of Object.entries(all[b].d.items)) {
          // "blocks" on an item of another team turns red over there
          const by = Object.entries(all[a].d.items).filter(
              ([k, q]) =>
                (q.links || []).some((v) => v.r === 'block' && v.inv && v.team === b && v.id === id) &&
                placeOf(all[a].d, k) &&
                !isDone(all[a].d, k),
            ),
            was = JSON.stringify(it.far);
          it.far = [
            ...(it.far || []).filter((f) => !f.l || f.team !== a),
            ...by
              .filter(([k]) => !(it.far || []).some((f) => !f.l && f.id === k))
              .map(([k, q]) => ({ id: k, title: q.title, team: a, l: 1 })),
          ];
          if (!it.far.length) delete it.far;
          if (JSON.stringify(it.far) !== was) {
            hit.add(a);
            hit.add(b);
          }
        }
  return hit;
}
const clean = (org, d) => {
    if (!scans(org)) {
      d.vulns = [];
      d.risks = [];
    }
    return d;
  },
  fresh = (org, t) => {
    const d = clean(org, org.sso || !['platform', 'web'].includes(t) ? blank(t) : t === 'web' ? sampleWeb() : sample());
    return org.jira ? inJira(d) : d;
  };
function inJira(d) {
  // no Inbox between teams there, and two columns more
  for (const [k, l] of [
    ['LA-142', ['q1-goal', 'customer-north']],
    ['LA-156', ['support']],
    ['LA-120', ['security']],
    ['LA-159', ['q1-goal']],
  ])
    if (d.items[k]) d.items[k].labels = l; // labels come from Jira as they are
  d.sent = [];
  d.news = [];
  d.needs = d.needs.filter((n) => n.ic !== 'fail');
  for (const e of d.epics) {
    delete e.teams;
    delete e.other;
  }
  ['ship', 'test'].forEach((c) => {
    const k = d.done.length > 2 && d.done.splice(2, 1)[0];
    if (k) {
      d.review.push(k);
      d.items[k].col = c;
    }
  });
  for (const it of [...Object.values(d.items), ...d.epics])
    if (it.text) it.text = apart(bodyOf(it.text), filesOf(it.text));
  const ks = d.team === 'platform' ? d.backlog.splice(-3) : [];
  if (ks.length) {
    d.also = [
      {
        id: 'run2',
        now: {
          no: 8,
          name: 'Support 8',
          goal: 'Every ticket answered within a day',
          weeks: 1,
          day: 2,
          start: day(12, 21),
        },
      },
    ];
    d.run2 = ks;
    ks.forEach((k, i) => {
      d.items[k].at = ['todo', 'prog', 'prog'][i];
    });
    d.items[ks[0]].kind = 'spike';
  }
  return d;
}
function startJira(S, git = 'GitHub') {
  Object.assign(S, start({ focus: S.focus, tab: S.tab, org: newOrg(0, { jira: 1, git }) }));
  S.d = fresh(S.org, 'platform');
  S.d.org = S.org;
  S.d.needs.push({
    ic: 'clock',
    c: Y,
    a: `Your Jira token stops working on ${dstr(S.org.token)}`,
    b: 'Make a new one before that. enter takes it',
    t: '1h',
    token: 1,
  });
}
function openTeam(S, name) {
  if (S.off) {
    S.toast = NO_LINE;
    return;
  }
  S.ov = [];
  if (name === S.d.team) {
    S.toast = `${name} is open. Lazyagile starts here until you choose another team`;
    return;
  }
  S.teams[S.d.team] = { d: S.d, undo: S.undo, redo: S.redo, wall: S.wall };
  for (const t of new Set([name, ...(S.org.plain || S.org.sso ? [] : ['platform', 'web'])]))
    S.teams[t] ||= { d: fresh(S.org, t), undo: [], redo: [], wall: '' };
  for (const t in S.teams) S.teams[t].d.org = S.org;
  for (const t of deliver(S.teams))
    Object.assign(S.teams[t], {
      undo: [],
      redo: [],
      wall: "The other team has seen it by now, so that can't be undone",
    });
  Object.assign(S, S.teams[name], {
    view: 0,
    pane: [0, 1, 0, 0, 0, 0],
    cur: name === 'web' ? { 5.2: 0, 5.4: 0 } : {},
    filter: null,
    look: 1,
    pend: '',
  });
  S.toast = `Opened ${name}. Lazyagile starts here until you choose another team`;
}
function startOver(S, plain, git = 'GitHub') {
  Object.assign(S, start({ focus: S.focus, tab: S.tab, org: newOrg(plain, { git }) }));
  S.d = clean(S.org, plain ? sample('acme') : sample());
  S.d.org = S.org;
  if (plain) S.toast = 'acme has no GitHub teams, so everyone shares this one';
  else pickTeam(S, 1);
}
function startAlone(S, first) {
  // signed in through the company, GitHub not connected: only teams made by hand
  Object.assign(S, start({ focus: S.focus, tab: S.tab, org: newOrg() }));
  Object.assign(S.org, {
    lone: 1,
    sso: 1,
    hidden: [],
    made: [first ? { n: 'Everyone', key: 'ALL', people: [] } : { n: 'Marketing', key: 'MAR', people: ['Ida', 'Nora'] }],
  });
  S.d = blank(S.org.made[0].n);
  S.d.org = S.org;
  if (first) return;
  S.d.needs.push({
    ic: 'user',
    c: Y,
    a: 'Viktor signed in, and is in no team',
    b: 'enter puts them in one',
    t: '1h',
    folk: 'Viktor',
  });
  S.toast = 'Opened Marketing, the team you are in';
}
const PROVIDERS = ['GitHub', 'GitLab', 'Forgejo'];
const helloRows = (o) =>
  o.sso ? ['git', 'later'] : o.step === 'own' ? [...PROVIDERS, 'sso'] : o.step === 'code' ? PROVIDERS : ['jira', 'own'];
function helloKey(S, o, key) {
  // the first start: where the work is kept, and how you sign in
  const l = helloRows(o),
    at = l[o.i];
  if (key === 'q' || key === 'Escape') {
    if (o.sso) o.sso = 0;
    else if (o.step) {
      o.step = '';
      o.i = 0;
    } else if (o.out) S.toast = 'You are signed out. Sign in to go on';
    else S.ov.pop();
  } else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'n' && o.sso) {
    startAlone(S);
    S.org.wait = 1;
    S.toast = '';
    S.ov = [{ t: 'none', out: 1 }];
  } else if (key === 'n' && o.step === 'own' && !o.sso) startOver(S, 1);
  else if (key === 'f' && o.step === 'own' && !o.sso) S.ov.push({ t: 'setup', i: 0 });
  else if (key !== 'Enter') return !!o.out;
  else if (at === 'jira')
    prompt(
      S,
      'Address of your Jira',
      (a) => {
        if (!/^(https:\/\/)?[\w-]+(\.[\w-]+)+\/?$/i.test(a)) {
          S.toast = 'It looks like acme.atlassian.net';
          return;
        }
        prompt(
          S,
          'Email of your Atlassian account',
          (m) => {
            if (!/^\S+@\S+\.\S+$/.test(m)) {
              S.toast = 'It looks like you@acme.com';
              return;
            }
            prompt(
              S,
              'API token',
              () => {
                o.step = 'code';
                o.i = 0;
                S.toast = 'Signed in to Jira. Lazyagile can do what you can do there';
              },
              {
                hide: 1,
                note: 'you make one in your Atlassian account, once',
                need: 'Paste the token from your Atlassian account',
              },
            );
          },
          { note: 'Jira asks for it together with a token', need: 'Type the email you use in Jira' },
        );
      },
      { note: 'acme.atlassian.net', need: 'Type the address, or esc to go back' },
    );
  else if (at === 'own')
    prompt(
      S,
      'Address of your server',
      (a) => {
        if (!/^(https:\/\/)?[\w-]+(\.[\w-]+)+(:\d+)?\/?$/i.test(a)) {
          S.toast = `It looks like ${HOME}`;
          return;
        }
        o.step = 'own';
        o.i = 0;
      },
      { text: HOME, max: 80, note: 'an admin gives you this', need: 'Type the address, or esc to go back' },
    );
  else if (at === 'sso') {
    o.sso = 1;
    o.i = 0;
  } else if (at === 'git' || at === 'later') {
    startAlone(S);
    if (at === 'git') {
      S.org.lone = 0;
      S.toast = 'Opened Marketing, the team you are in. b on an item makes a branch';
    }
  } else if (o.step === 'code') {
    const go = () => {
      startJira(S, at);
      pickTeam(S, 1);
    };
    if (at !== 'GitHub')
      askGit(S, at, (a) =>
        a === 'gitlab.com'
          ? go()
          : prompt(S, 'Access token', go, {
              hide: 1,
              note: `you make one in your ${at} settings, once`,
              need: `Paste the token from your ${at} settings`,
            }),
      );
    else go();
  } else startOver(S, 0, at);
  return true;
}
const CODE = 'K7QF-29XM',
  HOME = 'lazyagile.acme.com';
const askGit = (S, p, next) =>
  prompt(
    S,
    `Address of your ${p}`,
    (a) => {
      if (!/^(https:\/\/)?[\w-]+(\.[\w-]+)+(:\d+)?\/?$/i.test(a)) {
        S.toast = 'It looks like git.acme.com';
        return;
      }
      next(
        a
          .replace(/^https:\/\//i, '')
          .replace(/\/$/, '')
          .toLowerCase(),
      );
    },
    {
      text: p === 'GitLab' ? 'gitlab.com' : '',
      max: 80,
      note: p === 'GitLab' ? 'change it if acme runs its own' : 'git.acme.com, or codeberg.org',
      need: 'Type the address, or esc to go back',
    },
  ); // both can run on a server of your own. GitHub needs no question
function setupKey(S, o, key) {
  // the first person on a new server
  const rows = o.code ? ['gh', 'sso', 'end'] : ['code'],
    at = rows[o.i];
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), rows.length - 1));
  else if (key !== 'Enter') return false;
  else if (at === 'code')
    prompt(
      S,
      'Setup code',
      (t) => {
        if (t.toUpperCase().replace(/[^A-Z0-9]/g, '') !== CODE.replace('-', '')) {
          S.toast = 'That is not the code this server printed';
          return;
        }
        o.code = 1;
        o.i = 0;
        S.toast = 'You are the first admin of this server';
      },
      { note: `in this prototype: ${CODE}`, max: 12, need: 'Type the code from the server' },
    );
  else if (at === 'gh')
    menu(
      S,
      'Where is your code?',
      PROVIDERS.map((p, i) => [String(i + 1), `§${p}`.replace(/§(?!GitHub)/, ''), o.gh === p ? 'connected' : '', G]),
      (i) => {
        const p = PROVIDERS[i - 1],
          go = () => {
            o.gh = p;
            o.i = 1;
            S.toast = `${p === 'GitHub' ? '§GitHub' : p} is connected: acme, 14 teams, 342 repositories`;
          };
        if (p !== 'GitHub')
          askGit(S, p, () =>
            prompt(
              S,
              p === 'GitLab' ? 'Application ID' : 'Client ID',
              () =>
                prompt(S, p === 'GitLab' ? 'Secret' : 'Client secret', go, {
                  hide: 1,
                  need: `${p} shows it next to the ID`,
                }),
              {
                note: `add Lazyagile as an application in ${p} first`,
                need: `${p} shows it once Lazyagile is added there`,
              },
            ),
          );
        else go();
      },
      '§GitHub opens in your browser. The others ask for an address.',
    );
  else if (at === 'sso')
    prompt(
      S,
      'Address of your sign-in service',
      (a) => {
        if (!/^https:\/\/[\w-]+(\.[\w-]+)+/i.test(a)) {
          S.toast = 'It starts with https://, for example https://login.acme.com';
          return;
        }
        prompt(
          S,
          'Client ID',
          (id) =>
            prompt(
              S,
              'Client secret',
              () => {
                o.sso = a.replace(/^https:\/\//i, '').replace(/\/+$/, '');
                o.i = 2;
                S.toast = `Checked. People can sign in through ${o.sso}`;
              },
              { hide: 1, need: 'Your sign-in service shows it next to the ID' },
            ),
          { need: 'Your sign-in service shows it' },
        );
      },
      { max: 80, note: 'https://login.acme.com', need: 'Type the address, or esc to go back' },
    );
  else if (!o.gh && !o.sso) S.toast = 'Connect one of them first, or nobody can sign in';
  else {
    const gh = o.gh;
    if (gh) startOver(S, 0, gh);
    else {
      startAlone(S, 1);
    }
    S.toast = `The server is ready. Everyone else runs lazyagile login ${HOME}`;
  }
  return true;
}
function answered(S) {
  // only in the prototype: the person you nudged does their part
  const d = S.d,
    q = S.org.nudges.find((z) => z.by === 'you' && d.prs.some((p) => sameP(z)(p) && nudgeOn(d, p) === z));
  if (!q) return false;
  const p = d.prs.find(sameP(q)),
    by = prBy(d, p),
    name = prName(p);
  d.prs = d.prs.filter((z) => z !== p);
  let did = 'merged';
  if (p.group === 'review') {
    Object.assign(p, { group: 'ready', who: by, c: '', age: '1m' });
    d.prs.push(p);
    did = 'approved';
    if (by === 'you')
      d.needs.unshift({
        ic: 'pr',
        c: G,
        a: `Your #${p.n} is approved`,
        b: `${p.item}  ${p.title}`,
        t: 'now',
        key: p.item,
        pr: { repo: p.repo, n: p.n },
        st: 'approved',
      });
  } else if (p.group === 'author') {
    Object.assign(p, {
      group: 'review',
      who: p.ask ? 'you' : asks(d, p)[0][0],
      note: '',
      c: p.ask ? M : '',
      age: '1m',
    });
    if (p.ask)
      d.needs.unshift({
        ic: 'eye',
        c: Y,
        a: `${q.to} asks for your review on #${p.n}`,
        b: p.title,
        t: 'now',
        key: p.item || '',
      });
    delete p.ask;
    d.prs.unshift(p);
    did = 'pushed changes to';
  } else {
    d.prs.push(p);
    mergeNow(S, p);
  }
  log(d, 'pr', C, q.to, ` ${did} #${p.n}`);
  S.toast = `${q.to} ${did} ${name}, so your nudge is gone`;
  Object.assign(S, { undo: [], redo: [], wall: "Someone else did the last thing, so u can't undo it" });
  return true;
}
function stay(S, k) {
  // someone else moved the item you are on: stay on it, so the next key never changes another one
  if (!k || S.ov.length || (here(S) || {}).k === k) return;
  const was = S.pane[S.tab],
    n = S.tab === 1 ? colsOf(S.d).length : 1;
  for (let i = 0; i < n; i++) {
    if (S.tab === 1) S.pane[1] = i;
    goTo(S, k);
    if ((here(S) || {}).k === k) return;
  }
  S.pane[S.tab] = was;
}
function play(S) {
  const x = S.ov.length ? null : here(S);
  playOne(S);
  stay(S, x && x.k);
}
function playOne(S) {
  // only in the prototype: something happens elsewhere, and it reaches your desktop
  if (answered(S) || followed(S)) return;
  const d = S.d,
    step = ['at', 'pr', 'eye', 'nudge'][S.plays % 4],
    cn = S.org.cn++,
    need = (n) => d.needs.unshift({ t: 'now', ...n });
  S.plays++;
  if (d.team !== 'platform') {
    S.toast = 'This plays in team platform. S opens it';
    return;
  }
  if (step === 'at') {
    const k = ['LA-147', 'LA-142', 'LA-156'].find((q) => placeOf(d, q));
    if (!k) return;
    const it = d.items[k];
    it.comments = [
      ...(it.comments || []),
      { n: cn, who: 'Mira', t: 'now', text: '@you can we ship this before Friday?' },
    ];
    need({ ic: 'at', c: C, a: `Mira mentioned you in ${k}`, b: '"Can we ship this before Friday?"', key: k });
  } else if (step === 'pr') {
    const p = d.prs.find((q) => q.n === 88);
    if (!p || p.note !== 'running') {
      S.toast = 'server #88 has moved on already. Run it again for the next one';
      return;
    }
    p.note = 'checks';
    p.c = R;
    need({
      ic: 'pr',
      c: R,
      a: 'Your #88 failed its checks',
      b: `${p.item}  ${p.title}`,
      key: p.item,
      pr: { repo: p.repo, n: 88 },
      st: 'checks failed',
    });
  } else if (step === 'nudge') {
    const p = d.prs.find((q) => q.n === 91);
    if (!p || p.who !== 'you' || nudged(d, p)) {
      S.toast = 'server #91 has moved on already. Run it again for the next one';
      return;
    }
    S.org.nudges.push({ repo: p.repo, n: 91, to: 'you', by: 'Mira', t: 'now', st: prState(p)[0] });
    d.needs = d.needs.filter((z) => !z.a.includes('#91'));
    if (S.org.jira)
      p.comments = [...(p.comments || []), { n: cn, who: 'Mira', pub: 1, t: 'now', text: `@you ${ASKS.review}` }];
    need({
      ic: 'bell',
      c: Y,
      a: 'Mira nudged you about #91',
      b: `Waiting for your review: ${p.title}`,
      key: p.item,
      nudge: { repo: p.repo, n: 91 },
      st: prState(p)[0],
    });
  } else {
    const p = d.prs.find((q) => q.n === 415);
    if (!p || p.group !== 'review') {
      S.toast = 'api #415 has moved on already. Run it again for the next one';
      return;
    }
    p.who = 'you';
    p.c = M;
    need({ ic: 'eye', c: Y, a: 'Jonas asks for your review on #415', b: p.title, key: p.item || '' });
  }
  Object.assign(S, { undo: [], redo: [], wall: "Someone else did the last thing, so u can't undo it" });
}
function joinGitHub(S) {
  if (!S.org.lone) {
    S.toast = 'GitHub is connected already';
    return;
  }
  S.org.lone = 0;
  S.toast = 'Connected GitHub. b on an item makes a branch now';
}
function follow(S, ks) {
  // F: hear about an item you don't have. In Jira this is watching
  const d = S.d,
    l = ks.filter((k) => d.items[k].who !== 'you');
  if (!l.length) {
    S.toast = `${ks.length > 1 ? 'These are' : `${ks[0]} is`} yours, so you hear about ${ks.length > 1 ? 'them' : 'it'} already`;
    return;
  }
  const off = l.every((k) => follows(d, k)),
    name = l.length > 1 ? plural(l.length, 'item') : l[0];
  change(S, (q) => {
    q.follow = { ...q.follow };
    for (const k of l)
      if (off) delete q.follow[k];
      else q.follow[k] ||= 1;
    return off
      ? `You don't follow ${name} any more${S.org.jira ? ', in Jira too' : ''}`
      : `You follow ${name} now${S.org.jira ? ', and watch it in Jira' : ''}. What others do with it shows up under Needs you`;
  });
}
function followed(S) {
  // only in the prototype: someone works on an item you follow
  const d = S.d,
    k = Object.keys(d.follow || {}).find(
      (q) => d.follow[q] === 1 && placeOf(d, q) && !isDone(d, q) && d.items[q].who !== 'you',
    );
  if (!k) return false;
  const it = d.items[k],
    by = it.who || 'Mira',
    at_ = spot(d, k),
    to = { todo: 'prog', prog: 'review' }[at_],
    cn = S.org.cn++;
  const old = JSON.parse(JSON.stringify(d));
  d.follow[k] = 2;
  if (to) {
    put(d, k, to, true);
    if (!it.who) it.who = by;
    it.hist = [...(it.hist || []), [by, `moved it to ${toText(d, to)}`, '', 'now', 1]];
    log(d, 'run', M, by, ` moved ${k} to ${toText(d, to)}`);
  } else {
    it.comments = [...(it.comments || []), { n: cn, who: by, t: 'now', text: 'I start on this tomorrow.' }];
    log(d, 'msg', C, by, ` commented on ${k}`);
  }
  midway(d, old);
  d.needs = d.needs.filter((n) => !n.fol || n.key !== k);
  d.needs.unshift({
    ic: 'eye',
    c: C,
    a: to ? `${by} moved ${k} to ${toText(d, to)}` : `${by} commented on ${k}`,
    b: `You follow it. ${it.title}`,
    t: 'now',
    key: k,
    fol: 1,
  });
  Object.assign(S, { undo: [], redo: [], wall: "Someone else did the last thing, so u can't undo it" });
  return true;
}
function pickTeam(S, first) {
  S.ov.push({ t: 'teams', first, i: Math.max(0, myTeams(S).indexOf(S.d.team)) });
}
const peek = (S, t) => (t === S.d.team ? S.d : (S.teams[t] || {}).d || ((S.peek ||= {})[t] ||= fresh(S.org, t))),
  waitIn = (S, t) => (t === S.d.team ? 0 : needsOf(peek(S, t)).length);
const myTeams = (S) => {
  const l = yours(S.org),
    rank = (t) => (needsOf(peek(S, t)).length ? 1 : 0);
  return l
    .map((t, i) => [t, i])
    .sort((a, b) => rank(b[0]) - rank(a[0]) || a[1] - b[1])
    .map(([t]) => t);
}; // teams where something waits for you come first
function elsewhere(S) {
  const l = yours(S.org).filter((t) => waitIn(S, t)),
    n = l.reduce((q, t) => q + waitIn(S, t), 0);
  return !l.length
    ? ''
    : l.length === 1
      ? `${n} waiting for you in ${l[0]}`
      : `${n} waiting for you in ${l.length} other ${S.org.jira ? 'boards' : 'teams'}`;
}
const nameTaken = (S, t, but) => allTeams(S.org).some((n) => n !== but && n.toLowerCase() === t.toLowerCase());
const GROUPS_ = [
  ['Sales', ['Nora', 'Oskar']],
  ['Customer care', ['Lea', 'Tomas', 'Ida']],
  ['VPN users', ['Mira', 'Jonas', 'Priya', 'Sam', 'Lea', 'Tomas', 'Nora', 'Oskar', 'Ida']],
];
function addTeam(S) {
  // single sign-on has no teams of its own, so there they are made here, or from a group
  if (!S.org.sso) {
    S.toast = S.org.plain
      ? 'Teams come from GitHub. Make one there, and it shows up here'
      : `Teams come from ${from_(S.org)}. Make ${S.org.jira ? 'a board' : 'one'} there, and it shows up here`;
    return;
  }
  menu(
    S,
    'New team',
    [
      ['h', 'Make it by hand', 'you pick the people', g_],
      ['g', 'From a group at acme', 'the group decides who is in it', g_],
    ],
    (o) => {
      if (o === 'h') return newTeam(S);
      const l = GROUPS_.filter(([n]) => !nameTaken(S, n));
      if (!l.length) {
        S.toast = 'Every group is a team already';
        return;
      }
      menu(
        S,
        'Which group?',
        l.map(([n, p], i) => [String(i + 1), n, `${p.length} people`, g_]),
        (i) => newTeam(S, l[i - 1]),
        'Your sign-in service sends these groups.',
      );
    },
  );
}
function newTeam(S, group) {
  const make = (t) => {
    if (nameTaken(S, t)) {
      S.toast = `There is already a team called ${t}`;
      return;
    }
    const abc = (
        t
          .toUpperCase()
          .normalize('NFD')
          .replace(/[^A-Z]/g, '') + 'TEAM'
      ).slice(0, 9),
      used = ['LA', 'WEB', 'MB', ...S.org.made.map((m) => m.key)];
    let key = [3, 4, 2, 5, 6, 7].map((n) => abc.slice(0, n)).find((k) => !used.includes(k));
    for (let c = 65; !key || used.includes(key); c++) key = abc.slice(0, 2) + String.fromCharCode(c);
    S.org.made.push({ n: t, key, people: group ? [...group[1]] : [], ...(group ? { group: 1 } : {}) });
    const o = S.ov[S.ov.length - 1];
    if (o && o.t === 'admin') o.i = allTeams(S.org).length - 1;
    if (o && o.t === 'teams') o.i = myTeams(S).indexOf(t);
    if (group) {
      S.toast = `${t} is a team now, with the ${group[1].length} people of that group`;
      return;
    }
    S.ov.push({ t: 'crew', team: t, i: 0 });
    S.toast = `Made team ${t}. Who is in it, besides you?`;
  };
  if (group) make(group[0]);
  else prompt(S, 'Name of the new team', make, { max: 14, need: 'A team needs a name' });
}
function renameTeam(S, old) {
  const m = S.org.made.find((t) => t.n === old);
  if (!m) {
    S.toast = `${old} comes from ${from_(S.org)}, so its name changes there`;
    return;
  }
  prompt(
    S,
    'Rename team',
    (t) => {
      if (t === old) {
        S.toast = 'Nothing changed';
        return;
      }
      if (nameTaken(S, t, old)) {
        S.toast = `There is already a team called ${t}`;
        return;
      }
      m.n = t;
      S.org.hidden = S.org.hidden.map((q) => (q === old ? t : q));
      if (S.teams[old]) {
        S.teams[t] = S.teams[old];
        delete S.teams[old];
      }
      const all = new Set([S.d, ...Object.values(S.teams).map((q) => q.d)]),
        fix = (o, k) => {
          if (o[k] === old) o[k] = t;
        };
      for (const d of all) {
        fix(d, 'team');
        for (const z of d.sent) {
          fix(z, 'team');
          if (z.n) {
            fix(z.n, 'from');
            fix(z.n, 'via');
          }
        }
        for (const n of d.news) {
          fix(n, 'from');
          fix(n, 'via');
          if (n.back) fix(n.back, 'team');
          if (n.seen === `sent by team ${old}`) n.seen = `sent by team ${t}`;
        }
        for (const a of d.answers || []) fix(a, 'to');
        for (const e of d.epics) if (e.teams) e.teams = e.teams.map((q) => (q === old ? t : q));
        for (const k in d.items) {
          fix(d.items[k], 'from');
          for (const f of d.items[k].far || []) fix(f, 'team');
        }
      }
      for (const q of [S, ...Object.values(S.teams)]) Object.assign(q, { undo: [], redo: [] });
      S.toast = `Renamed ${old} to ${t}. Its items keep ${m.key} in their numbers`;
    },
    { text: old, max: 14, need: 'A team needs a name' },
  );
}
function adminKey(S, o, key) {
  // every team in the company
  const org = S.org,
    l = allTeams(org),
    n = l[o.i];
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'g' || key === 'G') o.i = key === 'g' ? 0 : l.length - 1;
  else if (key === 'a') addTeam(S);
  else if (key === 'p') everyone(S);
  else if (key === 'r') renameTeam(S, n);
  else if (key === 'w') {
    const m = org.made.find((q) => q.n === n);
    if (m && m.group) S.toast = `Who is in ${n} comes from its group at acme`;
    else if (m) S.ov.push({ t: 'crew', team: n, i: 0 });
    else S.toast = n === 'acme' ? 'Everyone in acme is in this team' : `Who is in ${n} comes from ${from_(S.org)}`;
  } else if (key === 'x') {
    const made = org.made.some((m) => m.n === n),
      off = org.hidden.includes(n),
      hide = () => {
        if (org.hidden.includes(n)) {
          org.hidden = org.hidden.filter((t) => t !== n);
          S.toast = `${n} shows up in Lazyagile again`;
        } else if (n === S.d.team) S.toast = `${n} is open right now. Switch to another team before you hide it`;
        else {
          org.hidden = [...org.hidden, n];
          S.toast = `Nobody sees ${n} in Lazyagile now. Its work is kept, and x shows it again`;
        }
      };
    if (made)
      menu(
        S,
        `Hide or delete ${n}`,
        [
          ['h', off ? 'Show it again' : 'Hide it', off ? '' : 'its work is kept', g_],
          ['d', 'Delete it', 'for good', R],
        ],
        (q) => (q === 'h' ? hide() : deleteTeam(S, n)),
      );
    else hide();
  } else if (key === ',' && (org.jira || org.sso)) return false;
  else if (key === ',')
    menu(
      S,
      'A team has the repositories where its role is',
      [
        ['m', cap1(roleName(org, 'maintain')), org.role === 'maintain' ? 'now' : '', G],
        ['w', cap1(roleName(org, 'write')), org.role === 'write' ? 'now' : '', G],
      ],
      (q) => {
        org.role = q === 'w' ? 'write' : 'maintain';
        S.toast = `Teams now have the repositories where their role is ${roleName(org)}`;
      },
      'It counts for every team in acme.',
    );
  else if (key === 'Enter') {
    if (yours(org).includes(n)) openTeam(S, n);
    else
      S.toast = org.hidden.includes(n)
        ? `${n} is hidden. x shows it again`
        : `You aren't in ${n}, so you can't open it`;
  } else return false;
  return true;
}
const dataOf = (S, team) => (team === S.d.team ? S.d : (S.teams[team] || {}).d),
  openOf = (d, n) =>
    d ? Object.keys(d.items).filter((k) => d.items[k].who === n && placeOf(d, k) && !isDone(d, k)) : [];
const NO_LINE = 'No connection, so nothing can change now. You can still read everything';
function leave(S, team, n) {
  // whoever leaves a team has no work there any more, and its admins hear about it
  const d = dataOf(S, team),
    ks = openOf(d, n),
    say = `${n} is out of ${team}`;
  if (!d) return say;
  for (const k of ks) {
    const it = d.items[k];
    it.who = '';
    it.hist = [...(it.hist || []), [n, 'left the team', '', 'now', 1]];
  }
  for (const e of d.epics) if (e.who === n) e.who = '';
  for (const p of d.prs) if (p.group === 'review' && p.who === n) Object.assign(p, { who: '', c: R });
  for (const v of d.vulns) if (v.on === n) v.on = '';
  log(d, 'user', Y, n, ' left the team');
  if (ks.length && roleOf(d, 'you') === 'admin')
    d.needs.unshift({
      ic: 'gone',
      c: Y,
      a: `${n} left ${team}`,
      b: `${plural(ks.length, 'item')} ${ks.length > 1 ? 'have' : 'has'} nobody now`,
      t: 'now',
      ks,
    });
  Object.assign(d === S.d ? S : S.teams[team], {
    undo: [],
    redo: [],
    wall: `${n} has left the team, so that can't be undone`,
  });
  return `${say}${ks.length ? `. ${plural(ks.length, 'open item')} ${ks.length > 1 ? 'have' : 'has'} nobody now, see Needs you` : ''}`;
}
function deleteTeam(S, n) {
  // only a team made by hand, and only when nothing in it is still open
  if (S.off) {
    S.toast = NO_LINE;
    return;
  }
  if (n === S.d.team) {
    S.toast = `${n} is open right now. Switch to another team before you delete it`;
    return;
  }
  const d = dataOf(S, n),
    all = [S.d, ...Object.values(S.teams).map((q) => q.d)],
    left =
      (d
        ? Object.keys(d.items).filter((k) => !d.items[k].parent && placeOf(d, k) && !isDone(d, k)).length +
          d.news.length
        : 0) +
      [...new Set(all)].flatMap((q) => q.sent).filter((z) => z.team === n && z.st === 'wait' && !z.given).length;
  if (left) {
    S.toast = `${n} still has ${plural(left, 'open item')}. Finish, close or send ${left > 1 ? 'them' : 'it'} to another team first`;
    return;
  }
  prompt(
    S,
    `Type ${n} to delete it`,
    (t) => {
      if (t.toLowerCase() !== n.toLowerCase()) {
        S.toast = `That isn't its name, so ${n} is still there`;
        return;
      }
      if (S.off) {
        S.toast = NO_LINE;
        return;
      }
      S.org.made = S.org.made.filter((m) => m.n !== n);
      S.org.hidden = S.org.hidden.filter((q) => q !== n);
      delete S.org.gone[n];
      delete S.teams[n];
      for (const q of new Set(all))
        if (q !== d)
          for (const k in q.items) for (const f of [...(q.items[k].far || [])]) if (f.team === n) farDone(q, k, f);
      const o = S.ov.findLast((q) => q.t === 'admin');
      if (o) o.i = Math.min(o.i, allTeams(S.org).length - 1);
      S.toast = `Deleted ${n}`;
    },
    { max: 14, note: 'its finished items go with it' },
  );
}
const SSO = ['Ida', 'Viktor'],
  crewOf = (S) => [...FOLK, ...SSO].filter((n) => !S.org.out.includes(n)); // everyone who has signed in through the company
const folkOf = (org) => ['you', ...FOLK, ...(org.sso ? SSO : [])],
  teamsWith = (S, n) =>
    S.org.out.includes(n)
      ? []
      : [
          ...(S.org.sso
            ? []
            : S.org.plain
              ? ['acme']
              : [
                  ...['platform', 'web'].filter((t) => teamOf(S.org, t).people.includes(n)),
                  ...({ Nora: ['mobile'], Oskar: ['data'] }[n] || []),
                ]),
          ...S.org.made.filter((m) => n === 'you' || m.people.includes(n)).map((m) => m.n),
        ],
  LAST = { Nora: '3d', Oskar: '6d', Viktor: '1h', Ida: '2d', Tomas: '1d' };
function everyone(S, n) {
  if (S.org.jira) {
    S.toast = 'On Jira there is no server of your own. Who may sign in is decided there';
    return;
  }
  S.ov.push({ t: 'folk', i: Math.max(0, folkOf(S.org).indexOf(n)) });
}
const placed = (S, n) => {
  for (const d of [S.d, ...Object.values(S.teams).map((t) => t.d)]) d.needs = d.needs.filter((q) => q.folk !== n);
};
function folkKey(S, o, key) {
  // everyone who has ever signed in on this server
  const org = S.org,
    l = folkOf(org),
    n = l[o.i],
    off = org.out.includes(n);
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'g' || key === 'G') o.i = key === 'g' ? 0 : l.length - 1;
  else if (S.off) S.toast = NO_LINE;
  else if (key === 'x' && off) {
    org.out = org.out.filter((q) => q !== n);
    if (!org.sso) for (const t in org.gone) org.gone[t] = org.gone[t].filter((q) => q !== n);
    S.toast = `${n} can sign in again${org.sso ? ', but is in no team yet' : '. Their teams come from GitHub'}`;
  } else if (key === 'x') {
    if (n === 'you') {
      S.toast = "You can't remove yourself. Another server admin can";
      return true;
    }
    const ts = teamsWith(S, n),
      has = ts.reduce((c, t) => c + openOf(dataOf(S, t), n).length, 0);
    menu(
      S,
      `Remove ${n} from this server?`,
      [['y', 'Yes, remove', has ? `${plural(has, 'open item')} ${has > 1 ? 'go' : 'goes'} to nobody` : '', Y]],
      () => {
        for (const t of ts) {
          if (dataOf(S, t)) leave(S, t, n);
          const m = org.made.find((q) => q.n === t);
          if (m) m.people = m.people.filter((q) => q !== n);
          else org.gone[t] = [...(org.gone[t] || []), n];
        }
        org.out.push(n);
        org.boss = org.boss.filter((q) => q !== n);
        placed(S, n);
        S.toast = `${n} is signed out everywhere and can't sign in. What they wrote stays`;
      },
      'Their comments and history stay. x on them later lets them back in.',
    );
  } else if (off) S.toast = `${n} is removed. x lets them back in`;
  else if (key === 'Enter') {
    if (n === 'you') {
      S.toast = "You can't change this for yourself. Another server admin can";
      return true;
    }
    const is = org.boss.includes(n);
    org.boss = is ? org.boss.filter((q) => q !== n) : [...org.boss, n];
    S.toast = is ? `${n} is no longer a server admin` : `${n} is a server admin now`;
  } else if (key === 'w') {
    if (!org.sso) {
      S.toast = 'Who is in a team comes from GitHub';
      return true;
    }
    if (n === 'you') {
      S.toast = 'You see every team already';
      return true;
    }
    const ts = org.made.filter((m) => !m.group && !m.people.includes(n)).slice(0, 9);
    if (!ts.length) S.toast = `${n} is in every team you can add people to`;
    else
      menu(
        S,
        `Put ${n} in`,
        ts.map((m, i) => [String(i + 1), m.n, '', '']),
        (i) => {
          ts[i - 1].people.push(n);
          placed(S, n);
          S.toast = `${n} is in ${ts[i - 1].n} now`;
        },
      );
  } else return false;
  return true;
}
function noneKey(S, o, key) {
  if (key === 'Enter') {
    S.ov = [];
    S.toast = `Jonas put you in ${S.d.team}`;
  } else if (key === 'x') signOut(S);
  return true;
}
function crewKey(S, o, key) {
  // who is in a team made by hand
  const m = S.org.made.find((t) => t.n === o.team),
    l = crewOf(S),
    n = l[o.i];
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'g' || key === 'G') o.i = key === 'g' ? 0 : l.length - 1;
  else if (key === ' ' || key === 'Enter') {
    const has = m.people.includes(n) ? openOf(dataOf(S, o.team), n).length : 0,
      go = () => {
        const out = m.people.includes(n);
        m.people = out ? m.people.filter((q) => q !== n) : [...m.people, n];
        placed(S, n);
        if (out) S.toast = leave(S, o.team, n);
      };
    if (S.off) S.toast = NO_LINE;
    else if (has)
      menu(
        S,
        `Take ${n} out of ${o.team}?`,
        [['y', 'Yes', `${plural(has, 'open item')} ${has > 1 ? 'go' : 'goes'} to nobody`, Y]],
        go,
      );
    else go();
  } else if (key === 'a') S.toast = 'Whoever has signed in once is on this list';
  else return false;
  return true;
}
// ---- comments ---
// comments stay in the company, except on a pull request: those are on GitHub too
const prNamed = (d, id) => d.prs.find((p) => prName(p) === id),
  isPub = (d, id, ep) => !ep && !d.items[id] && !!prNamed(d, id);
const hostOf = (d, id, ep) =>
    ep
      ? findEpic(d, id)
      : d.items[id] || d.news.find((n) => n.id === id) || prNamed(d, id) || (d.sent.find((z) => z.id === id) || {}).n,
  notes = (d, id, ep) => ((hostOf(d, id, ep) || {}).comments || []).filter((c) => !c.gone);
const names = (d, id, ep) =>
    [...new Set([...tm(d).people, ...notes(d, id, ep).map((c) => c.who)])].filter((n) => n !== 'you'),
  talkOf = (S) => {
    const x = here(S);
    return !x
      ? null
      : x.t === 'epic'
        ? [x.e.n, 1]
        : x.t === 'new'
          ? [x.n.id]
          : x.t === 'sent'
            ? [x.s.id]
            : x.t === 'pr'
              ? [prName(x.p)]
              : x.k && S.d.items[x.k]
                ? [x.k]
                : null;
  };
function openTalk(S, q = talkOf(S)) {
  if (!q) return nope(S, 'comment on');
  const l = notes(S.d, ...q);
  if (l.length) S.ov.push({ t: 'talk', id: q[0], epic: q[1], i: l.length - 1 });
  else writeNote(S, q[0], q[1]);
}
function writeNote(S, id, epic, text = '', edit, pub = isPub(S.d, id, epic)) {
  S.ov.push({ t: 'edit', say: 1, pub: pub ? 1 : 0, id, epic, edit, was: text, c: [...text], p: len(text) });
}
function saveNote(S, o) {
  const t = o.c.join('').trim();
  S.ov = S.ov.filter((q) => q !== o);
  if (!t || (o.edit && t === o.was)) {
    S.toast = o.edit ? 'Nothing changed' : 'Nothing sent';
    return;
  }
  const n = S.org.cn++;
  change(S, (d) => {
    const h = hostOf(d, o.id, o.epic);
    if (o.edit) {
      Object.assign(
        h.comments.find((c) => c.n === o.edit),
        { text: t, edited: 1, v: n },
      );
      return o.pub ? 'Changed your comment, on GitHub too' : 'Changed your comment';
    }
    const told = names(d, o.id, o.epic).filter(
        (q) =>
          tm(d).people.includes(q) &&
          t
            .toLowerCase()
            .match(/@[\w.]*\w/g)
            ?.includes('@' + q.toLowerCase()),
      ),
      who = !o.epic && h.who;
    if (who && who !== 'you' && !told.includes(who)) told.push(who);
    h.comments = [...(h.comments || []), { n, who: 'you', t: 'now', text: t, ...(o.pub ? { pub: 1 } : {}) }];
    const was = d.needs.length;
    d.needs = d.needs.filter((q) => q.ic !== 'at' || q.key !== o.id);
    log(d, 'msg', C, 'You', ` commented on ${cut(o.id, 14)}`);
    return `${o.pub ? 'Posted on GitHub' : 'Comment added'}${told.length ? `. ${told.join(' and ')} ${told.length > 1 ? 'see' : 'sees'} it under Needs you` : ''}${d.needs.length < was ? '. You answered, so it is off your own list' : ''}`;
  });
  const l = notes(S.d, o.id, o.epic),
    k = S.ov.find((q) => q.t === 'talk');
  if (k) {
    if (!o.edit) k.i = l.length - 1;
  } else S.ov.push({ t: 'talk', id: o.id, epic: o.epic, i: l.length - 1 });
}
const at_ = (S, o) => {
  const m =
    o.say &&
    o.c
      .slice(0, o.p)
      .join('')
      .match(/(?:^|\s)@([\w.]*)$/);
  return m
    ? names(S.d, o.id, o.epic)
        .filter((n) => n.toLowerCase().startsWith(m[1].toLowerCase()))
        .map((n) => [n, len(m[1])])
    : [];
}; // names that fit what is typed after @
function talkKey(S, o, key) {
  const l = notes(S.d, o.id, o.epic),
    c = l[o.i],
    mine = c.who === 'you',
    go = (i) => {
      o.i = Math.max(0, Math.min(i, l.length - 1));
    };
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j') go(o.i + 1);
  else if (key === 'k') go(o.i - 1);
  else if (key === 'g') go(0);
  else if (key === 'G') go(l.length);
  else if (key === 'c' || key === 'a') writeNote(S, o.id, o.epic);
  else if (key === 'r') writeNote(S, o.id, o.epic, mine ? '' : `@${c.who} `);
  else if (key === 'e') {
    if (mine) writeNote(S, o.id, o.epic, c.text, c.n, c.pub);
    else S.toast = `${c.who} wrote this one. r answers it`;
  } else if (key === 'x') {
    if (!mine) S.toast = `Only ${c.who} can delete this one`;
    else {
      const v = S.org.cn++;
      change(S, (d) => {
        Object.assign(
          hostOf(d, o.id, o.epic).comments.find((q) => q.n === c.n),
          { gone: 1, v },
        );
        return `Deleted your comment${c.pub ? ', on GitHub too' : ''}. u brings it back`;
      });
      go(o.i);
    }
  } else if (key === 'Enter') {
    const z = links(c.text);
    if (!z.length) S.toast = 'No link in this comment. r answers it';
    else if (z.length === 1) goLink(S, z[0]);
    else
      menu(
        S,
        'Open which one?',
        z.slice(0, 9).map((q, j) => [String(j + 1), cut(linkText(q), 50), '', '']),
        (i) => goLink(S, z[i - 1]),
      );
  } else if (key === 'u') undo(S);
  else if (key === 'U') redo(S);
  else return false;
  return true;
}
// ---- branches ---
function repoHits(S, o) {
  // its own branches, then where a new one could go: the likely repository first, then the team's, branches nobody linked, the rest you can push to
  const d = S.d,
    it = d.items[o.repo],
    ep = epicOf(d, o.repo),
    up = it.parent,
    mine = brOf(d, o.repo).filter((b) => !b.merged && b.name),
    have = brOf(d, o.repo).map((b) => b.repo),
    near = Object.keys(d.items)
      .filter((k) => k !== o.repo && ep && epicOf(d, k) === ep)
      .flatMap((k) => reposOf(d, k))
      .reduce((m, n) => ({ ...m, [n]: (m[n] || 0) + 1 }), {}),
    w = o.text.trim().toLowerCase().split(/\s+/),
    own = reposIn(d);
  const why = (n) =>
      n === it.src
        ? 'where it was reported'
        : up && reposOf(d, up).includes(n)
          ? `also has ${up}`
          : near[n]
            ? 'also in this epic'
            : '',
    rank = (n) => (n === it.src ? 0 : up && reposOf(d, up).includes(n) ? 1 : near[n] ? 2 : 3),
    fits = (t) => w.every((x) => t.toLowerCase().includes(x));
  const l = (ns, g) =>
    ns
      .filter((n) => fits(n) && !have.includes(n))
      .map((n) => ({ n, g, why: why(n), rank: rank(n) }))
      .sort((a, b) => a.rank - b.rank || (near[b.n] || 0) - (near[a.n] || 0));
  return [
    ...mine.filter((b) => fits(`${b.repo} ${b.name}`)).map((b) => ({ g: 'mine', n: b.repo, b, why: b.name })),
    ...l(own, 'team'),
    ...d.loose
      .filter((b) => !have.includes(b.repo) && fits(`${b.repo} ${b.name}`))
      .map((b) => ({ g: 'loose', n: b.repo, b, why: b.name })),
    ...l(
      ANY.filter((n) => !own.includes(n)),
      'rest',
    ),
  ];
}
function addRepo(S) {
  if (!loose_(S.d)) {
    S.toast = `These come from GitHub: every repository where your team has the role ${roleName(S.org)}`;
    return;
  }
  if (!S.org.jira && !onlyAdmins(S)) return;
  if (S.org.lone)
    return menu(
      S,
      'Adding a repository needs your GitHub account',
      [['g', 'Connect GitHub in your browser', '', G]],
      () => {
        joinGitHub(S);
        addRepo(S);
      },
    );
  const have = reposIn(S.d);
  picker(
    S,
    'Which repository?',
    ANY.filter((n) => !have.includes(n)),
    (n) =>
      change(S, (d) => {
        d.repoHide = (d.repoHide || []).filter((q) => q !== n);
        d.repoAdd = [...(d.repoAdd || []).filter((q) => q !== n), n];
        const back = (d.prsOff || []).filter((p) => p.repo === n);
        d.prs.push(...back);
        d.prsOff = (d.prsOff || []).filter((p) => p.repo !== n);
        return `${n} belongs to ${d.team} now, for everyone`;
      }),
  );
}
function hideRepo(S, n) {
  if (!loose_(S.d)) {
    S.toast = `These come from GitHub: every repository where your team has the role ${roleName(S.org)}`;
    return;
  }
  if (!S.org.jira && !onlyAdmins(S)) return;
  change(S, (d) => {
    d.repoAdd = (d.repoAdd || []).filter((q) => q !== n);
    d.repoHide = [...(d.repoHide || []), n];
    const off = d.prs.filter((p) => p.repo === n && !p.item);
    d.prs = d.prs.filter((p) => !off.includes(p));
    d.prsOff = [...(d.prsOff || []), ...off];
    return `Hid ${n} for everyone in ${d.team}. a adds it again`;
  });
}
const branchPick = (S, k) => {
  if (S.org.lone)
    return menu(
      S,
      'Making a branch needs your GitHub account',
      [['g', 'Connect GitHub in your browser', '', G]],
      () => {
        joinGitHub(S);
        branchPick(S, k);
      },
    );
  const o = { t: 'prompt', repo: k, label: `Branch for ${k} in`, text: '', i: 0 };
  o.i = Math.max(
    0,
    repoHits(S, o).findIndex((q) => q.g !== 'mine'),
  );
  S.ov.push(o);
};
function branchDo(S, k, q) {
  const b = q.b;
  if (!b) return makeBranch(S, k, q.n);
  if (q.g === 'loose') {
    change(S, (d) => {
      d.loose = d.loose.filter((z) => z.name !== b.name || z.repo !== b.repo);
      d.items[k].br = [...brOf(d, k), { repo: b.repo, name: b.name }];
      log(d, 'branch', C, 'You', ` linked ${cut(b.name, 12)} to ${k}`);
      return `Linked ${b.name} in ${b.repo} to ${k}`;
    });
    return;
  }
  const live = (d) => brOf(d, k).find((z) => z.repo === b.repo);
  menu(
    S,
    cut(`${b.name} in ${b.repo}`, 60),
    [
      ['r', 'Rename the branch', '', ''],
      ['x', `Unlink it from ${k}`, 'the branch stays', g_],
    ],
    (z) => {
      if (z === 'x')
        return change(S, (d) => {
          const it = d.items[k];
          it.br = it.br.filter((y) => y.repo !== b.repo);
          if (!it.br.length) delete it.br;
          d.loose.unshift({ repo: b.repo, name: b.name });
          return `Unlinked ${b.name} from ${k}. b can link it again`;
        });
      prompt(
        S,
        'Rename branch',
        (t) => {
          t = t.replace(/\s+/g, '-');
          if (t === b.name) S.toast = 'Nothing changed';
          else if (!/^[\w./-]+$/.test(t)) S.toast = 'A branch name can have letters, numbers, / . - and _';
          else
            change(S, (d) => {
              live(d).name = t;
              return `Renamed the branch in ${b.repo} to ${t}`;
            });
        },
        { text: b.name, max: 60, need: 'A branch needs a name' },
      );
    },
  );
}
function makeBranch(S, k, repo) {
  change(S, (d) => {
    const it = d.items[k],
      old = brOf(d, k).find((b) => b.name),
      name = old
        ? old.name
        : `${it.kind === 'bug' ? 'fix' : 'feat'}/${numOf(k)}-${it.title
            .toLowerCase()
            .replace(/[^a-z0-9]+/g, '-')
            .split('-')
            .filter(Boolean)
            .slice(0, 3)
            .join('-')}`.replace(/-$/, '');
    it.br = [...(it.br || []), { repo, name }];
    log(d, 'branch', C, 'You', ` branched ${k} in ${repo}`);
    return `Created ${name} in ${repo}, linked to ${k}`;
  });
  goTo(S, k);
}
// ---- pull requests and their items ---
const sameP = (p) => (q) => q.repo === p.repo && q.n === p.n,
  prBy = (d, p) =>
    (DETAIL[p.n] || [])[0] ||
    (p.group === 'author'
      ? p.who
      : (d.items[p.item] || {}).who && d.items[p.item].who !== p.who
        ? d.items[p.item].who
        : tm(d)
            .people.filter((n) => n !== p.who)
            .slice(-3)[p.n % 3]),
  asks = (d, p) =>
    tm(d)
      .people.filter((n) => n !== 'you' && n !== prBy(d, p))
      .map((n) => [n, d.prs.filter((q) => q.group === 'review' && q.who === n).length])
      .sort((a, b) => a[1] - b[1])
      .slice(0, 9),
  words = (t) =>
    t
      .toLowerCase()
      .split(/[^a-z0-9]+/)
      .filter((w) => w.length > 3);
function linkHits(S, o) {
  // items for a pull request: with nothing typed, the ones that look most like it
  const d = S.d,
    p = d.prs.find(sameP(o.link));
  if (!p) return [];
  const mine = words(p.title),
    score = (k) =>
      3 * words(d.items[k].title).filter((w) => mine.includes(w)).length +
      (openBr(d, k).some((b) => b.repo === p.repo) ? 2 : 0) +
      (reposOf(d, k).includes(p.repo) ? 1 : 0) +
      (d.items[k].who === prBy(d, p) ? 1 : 0) +
      (['prog', 'review'].includes(placeOf(d, k)) ? 1 : 0);
  const l = results(S, o.text)
    .filter((k) => placeOf(d, k) && !isDone(d, k) && k !== p.item)
    .map((k, i) => ({ k, s: o.text.trim() ? -i : score(k) }))
    .sort((a, b) => b.s - a.s)
    .slice(0, 9);
  return [...l, { make: 1 }, ...(p.item ? [{ none: 1 }] : [])];
}
function linkDo(S, link, q) {
  change(S, (d) => {
    const p = d.prs.find(sameP(link)),
      name = prName(p),
      was = p.item;
    if (q.none) {
      p.item = '';
      return `${name} is no longer linked to ${was}`;
    }
    if (q.k) {
      p.item = q.k;
      log(d, 'pr', C, 'You', ` linked #${p.n} to ${q.k}`);
      return `${name} belongs to ${q.k} now${was ? `, not ${was}` : ''}. When it merges, ${q.k} ${prsOf(d, q.k).length > 1 || openBr(d, q.k).length ? 'moves on' : 'is done'}`;
    }
    const k = newKey(d),
      by = prBy(d, p),
      to = d.now.idle ? 'backlog' : p.group === 'author' ? 'prog' : 'review';
    d.items[k] = {
      kind: 'task',
      title: p.title,
      pts: null,
      epic: '',
      who: tm(d).people.includes(by) ? by : '',
      subs: [],
    };
    put(d, k, to, true);
    p.item = k;
    log(d, 'plus', B, 'You', ` added ${k}`);
    return `Made ${k} from ${name}, in ${toText(d, to)}`;
  });
}
function askChanges(S, p) {
  prompt(
    S,
    `What should change in ${prName(p)}?`,
    (t) => {
      const cn = S.org.cn++;
      change(S, (d) => {
        const q = d.prs.find(sameP(p)),
          by = prBy(d, q);
        d.prs = d.prs.filter((z) => z !== q);
        Object.assign(q, {
          group: 'author',
          who: by,
          note: 'changes',
          c: Y,
          age: '1m',
          ask: t,
          comments: [...(q.comments || []), { n: cn, who: 'you', pub: 1, t: 'now', text: t }],
        });
        const i = d.prs.findLastIndex((z) => z.group !== 'ready');
        d.prs.splice(i + 1, 0, q);
        d.needs = d.needs.filter((z) => !z.a.includes(`#${p.n}`));
        log(d, 'eye', Y, 'You', ` asked for changes in #${p.n}`);
        return `Asked ${q.who} for changes in ${prName(p)}. Your comment is on the pull request`;
      });
    },
    { max: 200, need: 'Say what should change' },
  );
}
const canReview = (S, p) => {
  const by = prBy(S.d, p);
  if (p.group === 'review' && by !== 'you') return true;
  S.toast =
    by === 'you' && p.group === 'review'
      ? `You wrote ${prName(p)}, so someone else reviews it`
      : `${prName(p)} isn't waiting for a review: ${prState(p)[0]}`;
  return false;
};
function approve(S, p) {
  if (canReview(S, p))
    change(S, (d) => {
      const q = d.prs.find(sameP(p));
      d.prs = d.prs.filter((z) => z !== q);
      Object.assign(q, { group: 'ready', who: prBy(d, q), c: '', age: '1m' });
      d.prs.push(q);
      d.needs = d.needs.filter((z) => !z.a.includes(`#${p.n}`));
      log(d, 'ok', G, 'You', ` approved ${prName(p)}`);
      return `Approved ${prName(p)}. M merges it`;
    });
}
function reviewer(S, p) {
  if (p.group !== 'review') {
    S.toast = `${prName(p)} doesn't need a reviewer now: ${prState(p)[0]}`;
    return;
  }
  const l = asks(S.d, p);
  menu(
    S,
    `Who should review ${prName(p)}?`,
    l.map(([n, c], i) => [
      String(i + 1),
      n,
      n === p.who ? 'now' : c ? `${c} waiting already` : 'nothing waiting',
      n === p.who ? G : g_,
    ]),
    (o) =>
      change(S, (d) => {
        const q = d.prs.find(sameP(p));
        q.who = l[o - 1][0];
        q.c = '';
        return `Asked ${q.who} to review ${prName(p)}`;
      }),
  );
}
// A nudge reminds the person a pull request waits for: once a day for each of them, whoever sends it. It is over as soon as they did their part
const nudged = (d, p) => d.org.nudges.find((q) => sameP(p)(q) && q.to === p.who),
  nudgeOn = (d, p) => {
    const q = nudged(d, p);
    return q && q.st === prState(p)[0] ? q : null;
  },
  nudgeText = (q) => `${q.by === 'you' ? 'You' : q.by} nudged ${q.to} ${ago(q.t)}`;
const ASKS = {
  review: 'This is waiting for your review.',
  changes: 'This is waiting for your changes.',
  checks: 'The checks failed here. Can you take a look?',
  conflicts: 'This has conflicts with main. Can you take a look?',
  ready: 'This is approved, so you can merge it.',
};
function nudge(S, p) {
  const d = S.d,
    was = nudged(d, p),
    name = prName(p);
  if (p.group === 'review' && !p.who) return reviewer(S, p);
  if (p.who === 'you') {
    S.toast = 'This one is waiting for you';
    return;
  }
  if (p.note === 'running') {
    S.toast = 'Its checks are still running, so nobody has to do anything yet';
    return;
  }
  if (was) {
    S.toast = `${nudgeText(was)}. Once a day is enough`;
    return;
  }
  const add = () => S.org.nudges.push({ repo: p.repo, n: p.n, to: p.who, by: 'you', t: 'now', st: prState(p)[0] });
  if (!S.org.jira) {
    add();
    S.toast = `Nudged ${p.who} about ${name}. They see it under Needs you, and on their desktop if Lazyagile is open`;
    return;
  }
  const text = ASKS[p.group === 'author' ? p.note : p.group];
  menu(
    S,
    `Nudge ${p.who} with a comment on GitHub?`,
    [
      ['y', 'Yes, post it', '', ''],
      ['n', 'No', '', ''],
    ],
    (o) => {
      if (o === 'n') return;
      const cn = S.org.cn++;
      add();
      change(S, (q) => {
        const z = q.prs.find(sameP(p));
        z.comments = [...(z.comments || []), { n: cn, who: 'you', pub: 1, t: 'now', text: `@${p.who} ${text}` }];
        return `Posted on ${name}. GitHub tells ${p.who}`;
      });
    },
    `"@${p.who} ${text}" Everyone who can see the pull request can read it.`,
  );
}
function prKey(S, p, key) {
  // the same keys in the lists on Dev and on the page of a pull request
  switch (key) {
    case 'A':
      approve(S, p);
      return true;
    case 'M':
      merge(S, p);
      return true;
    case 'w':
      reviewer(S, p);
      return true;
    case 'R':
      if (canReview(S, p)) askChanges(S, p);
      return true;
    case 'b':
      S.toast = `Would check out ${prName(p)} in your ${p.repo} folder`;
      return true;
    case 'o':
      S.toast = `Would open ${prName(p)} in your browser`;
      return true;
    case 'e':
      S.ov.push({ t: 'prompt', link: { repo: p.repo, n: p.n }, label: `Item for ${prName(p)}`, text: '', i: 0 });
      return true;
    case 'n':
      nudge(S, p);
      return true;
    case 'x':
      S.toast = 'A pull request is closed on GitHub. o opens it there';
      return true;
  }
  return false;
}
function botKey(S, o, key) {
  // update pull requests that bots opened
  const l = S.d.bots,
    b = l[o.i],
    merge = (bs) =>
      menu(
        S,
        bs.length === 1 ? `Merge ${prName(bs[0])}?` : `Merge ${bs.length} updates?`,
        [['y', bs.length === 1 ? 'Yes, merge it' : 'Yes, merge them', '', '']],
        () => {
          change(S, (d) => {
            for (const q of bs) d.wait[q.repo] = (d.wait[q.repo] || 0) + 1;
            d.bots = d.bots.filter((q) => !bs.some((z) => sameP(z)(q)));
            log(d, 'merge', G, 'You', ` merged ${plural(bs.length, 'update')}`);
            return bs.length === 1 ? `Merged ${prName(bs[0])}` : `Merged ${bs.length} updates that passed their checks`;
          });
          final(S, bs.length === 1 ? `${prName(bs[0])} is merged` : 'The updates are merged');
        },
        `${bs.length === 1 ? 'Its' : 'Their'} checks passed. u can't undo a merge.`,
      );
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'u') undo(S);
  else if (key === 'U') redo(S);
  else if (!b) return false;
  else if (key === 'M') {
    if (b.st === 'ok') merge([b]);
    else S.toast = `${prName(b)} can't merge yet: ${b.st === 'fail' ? 'checks failed' : 'checks are running'}`;
  } else if (key === 'A') {
    const ok = l.filter((q) => q.st === 'ok');
    if (ok.length) merge(ok);
    else S.toast = 'None of them has passed its checks';
  } else if (key === 'Enter' || key === 'o') S.toast = `Would open ${prName(b)} in your browser`;
  else return false;
  o.i = Math.max(0, Math.min(o.i, S.d.bots.length - 1));
  return true;
}
// ---- closed items, finished epics, accepted risks ---
const closedKind = (S) => (S.tab === 3 ? 'epics' : S.tab === 5 && S.view === 3 ? 'risks' : 'items'),
  closedList = (d, kind) => (kind === 'epics' ? d.eold : kind === 'risks' ? d.risks : d.closed);
function reopen(S, c) {
  const it = c.k && S.d.items[c.k];
  if (it && it.parent && !placeOf(S.d, it.parent)) {
    S.toast = `${c.k} is part of ${it.parent}, which is closed too. Reopen that first`;
    return;
  }
  change(S, (d) => {
    d.closed = d.closed.filter((q) => (c.k ? q.k !== c.k : !q.n || q.n.id !== c.n.id));
    if (c.n) {
      d.news.unshift(c.n);
      return `${c.n.id} is back in the Inbox`;
    }
    if (it && it.parent) {
      d.items[it.parent].subs.push(c.k);
      return `${c.k} is part of ${it.parent} again`;
    }
    const to =
      lists(d).includes(c.was) && !['done', 'old'].includes(c.was) && !(d.now.idle && NOW.includes(c.was))
        ? c.was
        : 'backlog';
    put(d, c.k, to, true);
    log(d, 'run', M, 'You', ` reopened ${c.k}`);
    return `Reopened ${c.k}, in ${NOW.includes(to) ? (flowing(d) ? toText(d, to).replace(/^to do/, 'To do') : 'this sprint') : toText(d, to)}`;
  });
}
function reopenEpic(S, n) {
  change(S, (d) => {
    const e = d.eold.find((q) => q.n === n);
    d.eold = d.eold.filter((q) => q !== e);
    delete e.end;
    d.epics.push(e);
    return `${n} is open again, last in the list`;
  });
}
function closedKey(S, o, key) {
  const l = closedList(S.d, o.kind),
    c = l[o.i];
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'g') o.i = 0;
  else if (key === 'G') o.i = Math.max(0, l.length - 1);
  else if (key === 'u') undo(S);
  else if (key === 'U') redo(S);
  else if (!c) return false;
  else if (key === 'Enter') {
    if (o.kind === 'epics') S.ov.push({ t: 'epic', n: c.n, i: 0 });
    else if (c.k) S.ov.push({ t: 'card', k: c.k, i: 0 });
    else
      S.toast =
        o.kind === 'risks' ? 'Everything about it is below the list' : `Would open ${c.n.id} on GitHub in your browser`;
  } else if ((key === 'y' || key === 'Y') && o.kind !== 'risks')
    copy(S, key === 'Y', [
      c.k ? [c.k, S.d.items[c.k].title] : c.v ? [c.v.name, ''] : o.kind === 'epics' ? [c.n, ''] : [c.n.id, c.n.title],
    ]);
  else if (key === 'x') {
    if (o.kind === 'epics') reopenEpic(S, c.n);
    else if (o.kind === 'items') reopen(S, c);
    else
      change(S, (d) => {
        d.risks = d.risks.filter((q) => q.v.name !== c.v.name);
        const i = c.v.due ? d.vulns.findIndex((v) => !v.due || v.left > c.v.left) : -1;
        d.vulns.splice(i < 0 ? d.vulns.length : i, 0, c.v);
        return `${c.v.name} is back on the list${c.v.due ? `, due ${/^\d/.test(c.v.due) ? 'in ' : ''}${c.v.due}` : ''}`;
      });
  } else return false;
  o.i = Math.max(0, Math.min(o.i, closedList(S.d, o.kind).length - 1));
  return true;
}
function epicEnd(S, e) {
  // x on an epic
  if (oldEpic(S.d, e.n)) return reopenEpic(S, e.n);
  const n = epic(S.d, e).left.length,
    more = e.other || 0,
    drop = (d) => {
      d.epics = d.epics.filter((q) => q.n !== e.n);
      for (const q of [
        ...Object.keys(d.items)
          .filter((k) => !isDone(d, k))
          .map((k) => d.items[k]),
        ...d.news,
        ...d.sent.map((z) => z.n || {}),
      ])
        if (q.epic === e.n) q.epic = '';
    };
  menu(
    S,
    `Finish or delete ${e.n}`,
    [
      [
        'c',
        'Complete it',
        n ? `${plural(n, 'unfinished item')} ${n > 1 ? 'leave' : 'leaves'} it` : 'everything is done',
        n ? Y : G,
      ],
      ['d', 'Delete it', 'its items stay, without an epic', g_],
    ],
    (o) => {
      change(S, (d) => {
        drop(d);
        if (o === 'c') d.eold.unshift({ ...e, end: d.today });
        else for (const k in d.items) if (d.items[k].epic === e.n) d.items[k].epic = '';
        log(d, 'epic', M, 'You', ` ${o === 'c' ? 'completed' : 'deleted'} ${cut(e.n, 20)}`);
        return o === 'c' ? `${e.n} is complete. C shows finished epics` : `Deleted ${e.n}. u brings it back`;
      });
      if (S.filter) {
        S.filter = S.filter.filter((f) => f.by !== 'epic' || f.v !== e.n);
        if (!S.filter.length) S.filter = null;
      }
      S.pane[3] = 0;
    },
    more
      ? `${plural(more, 'item')} of it ${more > 1 ? 'are' : 'is'} still in team ${(e.teams || ['mobile']).join(' and ')}.`
      : undefined,
  );
}
// ---- settings and people ---
const settingRows = (d) => {
  const q = setOf(d),
    l = admins(d).length,
    j = d.org.jira;
  return [
    ...(j
      ? [
          ['site', 'Connected to', 'acme.atlassian.net'],
          ['cols', 'Columns on the board', `${JCOLS.length}, from Jira`],
        ]
      : []),
    ['flow', 'Work in sprints', q.flow ? 'no, the board keeps running' : j ? 'yes, from Jira' : 'yes'],
    ...(q.flow || j ? [] : [['weeks', 'Length of new sprints', plural(q.weeks, 'week')]]),
    ['caps', 'Most items in a column', capText(d)],
    hours(d) ? ['cols', 'Estimates', 'in hours, from Jira'] : ['points', 'Points to pick from', q.points.join('  ')],
    ...(scans(d.org) ? Object.keys(SEV) : []).map((v) => [
      v,
      `Fix ${v} vulnerabilities within`,
      q.days[v] ? plural(q.days[v], 'day') : 'no deadline',
    ]),
    [
      'people',
      j ? 'People' : 'People and roles',
      `${tm(d).people.length === 1 ? 'only you' : `${tm(d).people.length} people`}, ${j ? 'from Jira' : plural(l, 'admin')}`,
    ],
  ];
};
const TELL = { all: 'everything under Needs you', at: 'only when someone mentions or nudges you', none: 'nothing' },
  rowsOf = (S) => [
    ...settingRows(S.d),
    ['tell', 'Desktop notifications, only for you', TELL[S.tell]],
    ['me', 'Signed in as', signedIn(S.org)],
  ];
const signedIn = (org) =>
  org.jira ? `you, with a token until ${dstr(org.token)}` : `you, through ${org.sso ? 'acme' : 'GitHub'}`;
function signOut(S) {
  menu(
    S,
    'Sign out?',
    [['y', 'Yes, sign out', '', '']],
    () => {
      S.ov = [{ t: 'hello', out: 1, i: 0 }];
      S.toast = 'You are signed out on this computer';
    },
    'Someone else can sign in after that, or you with another account.',
  );
}
function newToken(S) {
  // Jira ends every token after a year at most
  prompt(
    S,
    'New API token',
    () => {
      S.org.token = TODAY + 365 * DAY;
      for (const d of [S.d, ...Object.values(S.teams).map((t) => t.d)]) d.needs = d.needs.filter((n) => !n.token);
      S.toast = `This token works until ${dstr(S.org.token)}. Lazyagile tells you two weeks before`;
    },
    { hide: 1, note: 'you make one in your Atlassian account', need: 'Paste the new token, or esc to go back' },
  );
}
const account = (S) =>
  S.org.jira
    ? menu(
        S,
        'Your account',
        [
          ['t', 'Use a new token', `this one works until ${dstr(S.org.token)}`, g_],
          ['o', 'Sign out', '', ''],
        ],
        (q) => (q === 't' ? newToken(S) : signOut(S)),
        'Atlassian ends every token after a year at most.',
      )
    : signOut(S);
const onlyAdmins = (S) => {
  if (roleOf(S.d, 'you') === 'admin') return true;
  S.toast = `Only admins of ${S.d.team} can change this: ${admins(S.d).join(' and ') || 'nobody yet'}`;
  return false;
};
function settingKey(S, o, key) {
  const d = S.d,
    l = rowsOf(S),
    [id, label] = l[(o.i = Math.min(o.i, l.length - 1))],
    q = setOf(d),
    save = (v, say) =>
      change(S, (e) => {
        e.set = { ...e.set, ...v };
        return say;
      });
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'u') undo(S);
  else if (key === 'U') redo(S);
  else if (key !== 'Enter') return false;
  else if (id === 'people') S.ov.push({ t: 'people', i: 0 });
  else if (id === 'me') account(S);
  else if (id === 'tell')
    menu(
      S,
      'What should reach your desktop?',
      [
        ['a', 'Everything under Needs you', S.tell === 'all' ? 'now' : '', G],
        ['m', 'Only when someone mentions or nudges you', S.tell === 'at' ? 'now' : '', G],
        ['n', 'Nothing', S.tell === 'none' ? 'now' : '', G],
      ],
      (q) => {
        S.tell = { a: 'all', m: 'at', n: 'none' }[q];
        S.toast = `Your desktop shows ${TELL[S.tell]} from now on`;
      },
      ':notify plays one, only in this prototype.',
    );
  else if (S.org.jira && ['site', 'cols', 'flow', 'caps'].includes(id))
    S.toast =
      id === 'site'
        ? ':welcome connects somewhere else'
        : 'This comes from the board in Jira. Change it there, and it changes here';
  else if (!S.org.jira && !onlyAdmins(S)) return true;
  else if (id === 'flow')
    menu(
      S,
      `Does ${d.team} work in sprints?`,
      [
        ['y', 'Yes, in sprints', q.flow ? '' : 'now', G],
        ['n', 'No, the board keeps running', q.flow ? 'now' : '', G],
      ],
      (w) => {
        if ((w === 'n') === !!q.flow) S.toast = 'Nothing changed';
        else if (w === 'n') sprintsOff(S);
        else sprintsOn(S);
      },
      q.flow
        ? 'What is on the board becomes the first sprint.'
        : 'The board stays as it is. Planned sprints go back to the backlog.',
    );
  else if (id === 'caps')
    menu(
      S,
      'A limit for which column?',
      COLS.slice(0, 3).map(([l, n], i) => [String(i + 1), n, q.caps[l] ? `at most ${q.caps[l]}` : 'no limit', g_]),
      (i) => {
        const [l, n] = COLS[i - 1];
        prompt(
          S,
          `Most items in ${n}`,
          (t) => {
            if (!/^\d{0,2}$/.test(t)) {
              S.toast = `Can't read "${cut(t, 20)}" as a number`;
              return;
            }
            save(
              { caps: { ...q.caps, [l]: +t || 0 } },
              +t ? `More than ${+t} in ${n} shows in red from now on` : `${n} has no limit`,
            );
          },
          { text: q.caps[l] ? String(q.caps[l]) : '', max: 2, empty: 1, note: 'a number, or empty for no limit' },
        );
      },
      'Too many still fit, but the board shows it in red.',
    );
  else if (id === 'weeks')
    menu(
      S,
      'How long are new sprints?',
      [1, 2, 3, 4].map((w) => [String(w), plural(w, 'week'), w === q.weeks ? 'now' : '', G]),
      (w) => save({ weeks: +w }, `New sprints are ${plural(+w, 'week')} long. The ones you planned stay as they are`),
      'Sprints that exist already keep their length.',
    );
  else if (id === 'points') {
    const sets = [
      [1, 2, 3, 5, 8],
      [1, 2, 3, 5, 8, 13],
      [1, 2, 4, 8],
      [1, 2, 3, 4, 5],
    ];
    menu(
      S,
      'Points to pick from',
      sets.map((z, i) => [String(i + 1), z.join('  '), String(z) === String(q.points) ? 'now' : '', G]),
      (i) =>
        save(
          { points: sets[i - 1] },
          `Items can have ${sets[i - 1].slice(0, -1).join(', ')} or ${sets[i - 1].at(-1)} points`,
        ),
      'Items keep the points they have.',
    );
  } else
    prompt(
      S,
      label,
      (t) => {
        const n = t ? +t : 0;
        if (!/^\d{0,3}$/.test(t)) {
          S.toast = `Can't read "${cut(t, 20)}" as a number of days`;
          return;
        }
        change(S, (e) => {
          const by = n - q.days[id];
          e.set = { ...e.set, days: { ...q.days, [id]: n } };
          for (const v of [...e.vulns, ...e.risks.map((z) => z.v)])
            if (v.sev === id) {
              v.left = n ? v.left + by : 0;
              v.due = n ? dueOf(e, v.left) : '';
            }
          e.vulns.sort((a, b) => !a.due - !b.due || a.left - b.left);
          return n
            ? `${id[0].toUpperCase() + id.slice(1)} vulnerabilities should be fixed within ${plural(n, 'day')}`
            : `${id[0].toUpperCase() + id.slice(1)} vulnerabilities have no deadline`;
        });
      },
      { text: q.days[id] ? String(q.days[id]) : '', max: 3, empty: 1, note: 'days, or empty for no deadline' },
    );
  return true;
}
function peopleKey(S, o, key) {
  const d = S.d,
    l = tm(d).people,
    n = l[o.i],
    made = tm(d).made;
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'u') undo(S);
  else if (key === 'U') redo(S);
  else if (S.org.jira && 'TEnter'.includes(key))
    S.toast = 'People and roles come from Jira. An admin changes them there';
  else if (key === 'T' && !made) {
    // only in the prototype: plays someone who is taken out of the team on GitHub
    if (S.off) S.toast = NO_LINE;
    else if (n === 'you') S.toast = 'T plays someone else leaving. j goes to them';
    else {
      (S.org.gone[d.team] ||= []).push(n);
      S.toast = leave(S, d.team, n);
      o.i = Math.min(o.i, tm(d).people.length - 1);
    }
  } else if (key === 'a') {
    if ((S.org.made.find((q) => q.n === d.team) || {}).group)
      S.toast = `Who is in ${d.team} comes from its group at acme`;
    else if (made) S.ov.push({ t: 'crew', team: d.team, i: 0 });
    else S.toast = `Who is in ${d.team} comes from ${from_(S.org)}, so add people there`;
  } else if (key === 'Enter') {
    if (!onlyAdmins(S)) return true;
    if (n === 'you') S.toast = "You can't change your own role. Another admin can";
    else
      menu(
        S,
        `What can ${n} do?`,
        Object.entries(ROLES).map(([r, [t, w]]) => [r[0], `${t}, ${w}`, roleOf(d, n) === r ? 'now' : '', G]),
        (r) => {
          const role = Object.keys(ROLES).find((q) => q[0] === r);
          change(S, (e) => {
            e.roles = { ...e.roles, [n]: role };
            const has =
              role === 'reader'
                ? Object.keys(e.items).filter((k) => e.items[k].who === n && placeOf(e, k) && !isDone(e, k)).length
                : 0;
            return `${n} is now ${role === 'admin' ? 'an' : 'a'} ${role} of ${e.team}${has ? `, but still has ${plural(has, 'item')}` : ''}`;
          });
        },
      );
  } else return false;
  return true;
}
function shutIn(d, k, why) {
  const it = d.items[k];
  d.closed.unshift({ k, t: 'now', who: 'You', was: placeOf(d, k), ...(why ? { why } : {}) });
  put(d, k, null);
  it.subs.forEach((q) => finish(d, q));
  return finish(d, k);
}
const REASONS = [
    ['w', "Won't do"],
    ['d', 'Duplicate'],
    ['c', 'Cannot reproduce'],
    ['o', 'Out of date'],
  ],
  reason = (S, what, act) =>
    menu(
      S,
      `Why close ${what}?`,
      REASONS.map(([k, t]) => [k, t, '', '']),
      (o) => act(REASONS.find(([k]) => k === o)[1]),
      'Jira has no closed, so it becomes Done with this reason.',
    );
function shut(S, k, why) {
  // x on an item
  if (!S.d.items[k].parent && isDone(S.d, k)) {
    S.toast = `${k} is done, and counts in the sprint and its epic. To drop it, move it out of Done first`;
    return;
  }
  if (S.org.jira && !why) return reason(S, k, (q) => shut(S, k, q));
  S.ov = S.ov.filter((o) => o.t !== 'card' || (o.k !== k && S.d.items[k].parent));
  change(S, (d) => {
    const it = d.items[k],
      up = it.parent,
      freed = shutIn(d, k, why);
    return `${why ? `${k} is Done in Jira, with the reason ${why}` : up ? `Removed ${k} from ${up}` : `Closed ${k}`}${freed}. C shows closed items`;
  });
}
function refuse(S, n) {
  // x in the Inbox
  const drop = (d) => {
    d.news = d.news.filter((q) => q.id !== n.id);
  };
  if (n.own)
    return prompt(
      S,
      `Why close ${n.id} for good?`,
      (t) =>
        change(S, (d) => {
          drop(d);
          const it = d.items[n.id];
          d.closed.unshift({ k: n.id, t: 'now', who: 'You', was: 'backlog', why: t });
          it.hist = [...(it.hist || []), ['You', 'closed it', t, 'now']];
          unstick(d, n.id);
          finish(d, n.id);
          log(d, 'ok', G, 'You', ` closed ${n.id}`);
          return `Closed ${n.id} for good. C shows closed items`;
        }),
      { empty: 1, max: 300, note: 'can be empty' },
    );
  prompt(
    S,
    `Why deny ${n.id}? Team ${n.from} gets it back with this`,
    (t) =>
      change(S, (d) => {
        drop(d);
        if (n.via) (d.answers ||= []).push({ id: n.id, to: n.via, why: t, comments: n.comments });
        log(d, 'fail', R, 'You', ` denied ${n.id}`);
        return `Denied ${n.id}. It is back in team ${n.from}'s Inbox with your reason`;
      }),
    { need: `Team ${n.from} needs a reason, so they know what to do next`, max: 300 },
  );
}
const COLKEY = { prog: 'p', review: 'r', 'review:test': 't', 'review:ship': 'l', done: 'd' },
  colKeys = (d, ks = []) =>
    colsOf(d)
      .slice(1)
      .map(([l, n]) =>
        ks.length && ks.every((k) => refused(d, k, l) && spot(d, k) !== l)
          ? [COLKEY[l], n, 'Jira wants Testing first', Y]
          : [COLKEY[l], n, '', ''],
      ),
  colTo = (d) =>
    Object.fromEntries(
      colsOf(d)
        .slice(1)
        .map(([l]) => [COLKEY[l], l]),
    );
function moveMenu(S) {
  const x = here(S),
    s = sprint(S.d);
  if (x && x.t === 'sent') {
    S.toast =
      x.s.st === 'taken'
        ? `Team ${x.s.team} has taken ${x.s.id}, so it stays with them`
        : `${x.s.id} is with team ${x.s.team}. x takes it back`;
    return;
  }
  if (!x || !(x.t === 'new' || x.k)) return nope(S, 'move');
  const plan = {},
    small = [
      ...S.d.plans.slice(0, 8).map((p, i) => {
        const q = i ? String(i + 1) : 'n';
        plan[q] = p.id;
        return [q, `Sprint ${p.no}${i ? '' : ', the next one'}`, ...freeText(freeIn(S.d, i + 1))];
      }),
      ...(S.d.also || []).map((a) => {
        plan.a = a.id;
        return ['a', `${nowName(a.now)}, also running`, '', ''];
      }),
      ['b', 'Backlog', plural(S.d.backlog.length, 'item'), g_],
    ];
  if (x.t === 'new')
    return menu(
      S,
      `Move ${x.n.id} to`,
      [
        ...(S.d.now.idle
          ? []
          : [
              flowing(S.d)
                ? ['s', 'To do, on the board', plural(S.d.todo.length, 'item'), g_]
                : ['s', 'This sprint', ...paceText(s.behind)],
            ]),
        ...small,
        ...(others(S.d).length ? [['t', 'Another team', othersText(S.d), g_]] : []),
      ],
      (o) => {
        if (o !== 't') return take(S, x.n, { s: 'todo', b: 'backlog', ...plan }[o]);
        teamMenu(
          S,
          x.n.id,
          (team) => {
            if (!x.n.own && x.n.from === team)
              S.toast = `${x.n.id} came from team ${team}. x denies it, and they get it back`;
            else if (x.n.back)
              prompt(S, `Comment for team ${team}`, (t) => send(S, x.n.id, team, t, x.n), {
                empty: 1,
                max: 300,
                note: 'can be empty',
              });
            else send(S, x.n.id, team, '', x.n);
          },
          'It goes to their Inbox. They take it or deny it.',
        );
      },
    );
  if (!itemHere(S, 'move')) return;
  const up = S.d.items[x.k].parent,
    cols = colKeys(S.d, [x.k]),
    to = (o) =>
      o === 't' && others(S.d).length
        ? teamMenu(S, x.k, (team) => send(S, x.k, team), 'It goes to their Inbox. They take it or deny it.')
        : move(S, x.k, { s: 'todo', b: 'backlog', ...colTo(S.d), ...plan }[o]);
  if (up) return menu(S, `Move ${x.k} to`, [['s', 'To do', '', ''], ...cols], to, `It is in the same sprint as ${up}.`);
  menu(
    S,
    `Move ${x.k} to`,
    [
      ...(S.d.now.idle
        ? []
        : [flowing(S.d) ? ['s', 'To do', '', ''] : ['s', 'To do, this sprint', ...paceText(s.behind)], ...cols]),
      ...small,
      ...(isDone(S.d, x.k) || !others(S.d).length ? [] : [['t', 'Another team', othersText(S.d), g_]]),
    ],
    to,
  );
}
// ---- several items at once: v marks them, and then one key changes them all ---
const PICKED = 'mwepixDHLv';
function pick(S) {
  const x = here(S),
    k = x && x.k && placeOf(S.d, x.k) ? x.k : itemHere(S, 'select');
  if (!k) return;
  S.sel = S.sel.includes(k) ? S.sel.filter((q) => q !== k) : [...S.sel, k];
  const l = listOf(S),
    i = at(S);
  if (S.sel.includes(k) && i < l.length - 1) S.cur[slot(S)] = i + 1;
}
const pointOpts = (d) =>
  setOf(d)
    .points.map((v) => [v < 10 ? String(v) : 't', plural(v, 'point'), '', ''])
    .concat([['0', 'None yet', '', '']]);
function several(S, key) {
  // m w e p i x H L on everything that is marked
  const d = S.d,
    all = S.sel,
    top = all.filter((k) => !d.items[k].parent),
    left = all.length - top.length,
    n = plural(all.length, 'item'),
    rest = (did) =>
      did < all.length
        ? `. ${plural(all.length - did, 'other')} stayed as ${all.length - did > 1 ? 'they were' : 'it was'}`
        : '',
    end = () => {
      S.sel = [];
    };
  const moving = S.tab === 1 && top.length ? top : all;
  const go = (to, keep, note, keys = moving) => {
    const want = note ? [] : keys.filter((k) => wantsNote(S, k, to));
    if (want.length)
      return askNote(S, want, (t) => {
        S.sel = all.filter((k) => S.d.items[k]);
        go(
          to,
          keep,
          t,
          keys.filter((k) => S.d.items[k]),
        );
      });
    change(S, (q) => {
      const ks = keys.filter((k) => spot(q, k) !== to && !refused(q, k, to) && (!q.items[k].parent || isNow(to))),
        up = to === 'todo' || !isNow(to);
      let freed = '';
      if (!ks.length) {
        S.toast = keys.some((k) => refused(q, k, to) && spot(q, k) !== to)
          ? "Jira doesn't let these go straight to Done. The rules of your board there decide that"
          : 'They are there already';
        return false;
      }
      for (const k of up ? [...ks].reverse() : ks) {
        if (note && !q.items[k].parent) q.items[k].extra = { [NOTE]: note, ...q.items[k].extra };
        put(q, k, to, true);
        if (to === 'prog' && !q.items[k].who) q.items[k].who = 'you';
        if (to === 'done') freed += finish(q, k);
      }
      log(
        q,
        to === 'done' ? 'ok' : 'run',
        to === 'done' ? G : M,
        'You',
        to === 'done'
          ? ` finished ${plural(ks.length, 'item')}`
          : ` moved ${plural(ks.length, 'item')} to ${toText(q, to).replace(/^(the|to) /, '')}`,
      );
      return `${plural(ks.length, 'item')} ${to === 'todo' ? `${ks.length > 1 ? 'are' : 'is'} now` : 'moved to'} ${toText(q, to)}${rest(ks.length)}${freed}${over(q, to)}`;
    });
    if (!keep) end();
  };
  const none = () => {
    S.toast = 'Only subtasks are selected, and they follow their item';
  };
  if (key === 'v') pick(S);
  else if (key === 'H' || key === 'L') {
    const step = key === 'L' ? 1 : -1;
    if (S.tab !== 1 && S.tab !== 2) {
      S.toast = 'H and L carry items on Board and Backlog';
      return;
    }
    const row_ = S.tab === 1 ? colsOf(d).map(([l]) => l) : ['backlog', ...side(d)],
      on = [...new Set(moving.map((k) => row_.indexOf(spot(d, k))))],
      from = on.length === 1 && on[0] >= 0 ? on[0] : S.pane[S.tab];
    if (S.tab === 1) {
      if (!top.length && on.length > 1) {
        S.toast = 'These subtasks have different statuses. m gives them the same one';
        return;
      }
      const p = from + step;
      if (colsOf(d)[p]) {
        if (top.length) S.pane[1] = p;
        go(colsOf(d)[p][0], 1);
        goTo(S, moving[0]);
      }
      return;
    }
    const to = from ? from + step : step > 0 ? look(S) : -1;
    if (to === 0) go('backlog', 1);
    else if (side(d)[to - 1]) go(side(d)[to - 1], 1);
    else if (flowing(d)) {
      if (step > 0) S.toast = 'They are on the board already. 2 opens the board';
    } else if (step > 0) S.toast = 'No sprint is planned after this one. s and then a plans one';
  } else if (key === 'm') {
    const plan = {},
      idle = d.now.idle,
      out = top.filter((k) => !isDone(d, k));
    if (!top.length && idle) return none();
    menu(
      S,
      `Move ${plural(moving.length, 'item')} to`,
      [
        ...(idle ? [] : [['s', flowing(d) ? 'To do' : 'To do, this sprint', '', ''], ...colKeys(d, moving)]),
        ...(top.length
          ? [
              ...d.plans.slice(0, 8).map((p, i) => {
                const q = i ? String(i + 1) : 'n';
                plan[q] = p.id;
                return [q, `Sprint ${p.no}${i ? '' : ', the next one'}`, ...freeText(freeIn(d, i + 1))];
              }),
              ...(d.also || []).map((a) => {
                plan.a = a.id;
                return ['a', `${nowName(a.now)}, also running`, '', ''];
              }),
              ['b', 'Backlog', '', ''],
              ...(others(d).length && out.length ? [['t', 'Another team', othersText(d), g_]] : []),
            ]
          : []),
      ],
      (o) =>
        o === 't' && others(S.d).length
          ? teamMenu(
              S,
              plural(out.length, 'item'),
              (team) => {
                change(S, (q) => {
                  for (const k of out) sendIn(q, k, team);
                  return `Sent ${plural(out.length, 'item')} to team ${team}'s Inbox${rest(out.length)}. u takes them back until they answer`;
                });
                end();
              },
              'They go to their Inbox. They take them or deny them.',
            )
          : go({ s: 'todo', b: 'backlog', ...colTo(S.d), ...plan }[o]),
      `${pts(d, top)} points together.`,
    );
  } else if (key === 'w')
    whoMenu(S, `Who takes ${n}?`, (p) => {
      change(S, (q) => {
        for (const k of all) q.items[k].who = p;
        return p ? `${p === 'you' ? 'You have' : p + ' has'} ${n}` : `Nobody has these ${n} now`;
      });
      end();
    });
  else if (key === 'x') {
    const ks = all.filter((k) => d.items[k].parent || !isDone(d, k)).filter((k) => !all.includes(d.items[k].parent));
    if (!ks.length) {
      S.toast = 'These are done, and count in the sprint. To drop them, move them out of Done first';
      return;
    }
    const go_ = (why) => {
      change(S, (q) => {
        let freed = '';
        for (const k of ks) freed += shutIn(q, k, why);
        return `Closed ${plural(ks.length, 'item')}${why ? ` with the reason ${why}` : ''}${rest(ks.length)}${freed}. C shows closed items, u brings them back`;
      });
      end();
    };
    if (S.org.jira) reason(S, plural(ks.length, 'item'), go_);
    else go_();
  } else if (key === 'i')
    prioMenu(S, `Priority of ${n}`, 0, (p) => {
      change(S, (q) => {
        for (const k of all) q.items[k].pri = p;
        return `${n} ${all.length > 1 ? 'have' : 'has'} priority ${PRIO[p][0]} now`;
      });
      end();
    });
  else if (key === 'D') duePrompt(S, all, end);
  else if (key === 'F') {
    follow(S, all);
    end();
  } else if (!top.length) none();
  else if (key === 'p' && hours(d)) hoursPrompt(S, top, end);
  else if (key === 'p')
    menu(
      S,
      `Points for ${plural(top.length, 'item')}`,
      pointOpts(d),
      (o) => {
        if (o === 't') o = 13;
        change(S, (q) => {
          for (const k of top) q.items[k].pts = +o || null;
          return `${plural(top.length, 'item')} now ${top.length > 1 ? 'have' : 'has'} ${+o ? `${plural(+o, 'point')}${top.length > 1 ? ' each' : ''}` : 'no points'}${rest(top.length)}`;
        });
        end();
      },
      'Each of them gets this many.',
    );
  else if (key === 'e')
    epicMenu(
      S,
      plural(top.length, 'item'),
      (o, e) => {
        change(S, (q) => {
          for (const k of top) q.items[k].epic = e ? e.n : '';
          return `${plural(top.length, 'item')} ${top.length > 1 ? 'are' : 'is'} ${e ? `part of ${e.n}` : 'in no epic'} now${rest(top.length)}`;
        });
        end();
      },
      [['0', 'None', '', '']],
    );
}
const nope = (S, what) => {
  S.toast = `Nothing to ${what} here`;
};
function itemHere(S, what) {
  const x = here(S);
  if (x && x.k && placeOf(S.d, x.k)) return x.k;
  if (x && x.k && S.d.items[x.k] && closedAt(S.d, x.k)) {
    S.toast = `${x.k} is closed. Open it and press x to reopen it`;
    return null;
  }
  if (x && x.k && S.d.news.some((n) => n.id === x.k)) {
    S.toast = `${x.k} is in the Inbox. enter opens it, and there you decide`;
    return null;
  }
  nope(S, what);
  return null;
}
const openPr = (S, p) => S.ov.push({ t: 'pr', at: { repo: p.repo, n: p.n } });
function otherRun(S) {
  // Jira can run several sprints at once. The board shows one of them, gs the next
  const d = S.d,
    a = (d.also || [])[0];
  if (!a) {
    S.toast = S.org.jira ? 'Only one sprint is running on this board' : 'A team has one running sprint';
    return;
  }
  for (const l of NOW) for (const k of d[l]) d.items[k].at = l;
  const was = { id: a.id, now: d.now },
    out = NOW.flatMap((l) => d[l]),
    into = d[a.id];
  for (const l of NOW) d[l] = [];
  for (const k of into) {
    d[d.items[k].at || 'todo'].push(k);
    delete d.items[k].at;
  }
  d[a.id] = out;
  d.now = a.now;
  d.also = [...d.also.slice(1), was];
  S.sel = [];
  S.toast = `${nowName(d.now)} is on the board now. gs goes back to ${nowName(was.now)}`;
}
function openHere(S) {
  const x = here(S);
  if (!x) return;
  const asked = x.t === 'need' && x.n.ic === 'eye' && S.d.prs.find((p) => x.n.a.endsWith(`#${p.n}`));
  if (asked) return openPr(S, asked);
  if (x.t === 'need' && x.n.ic === 'pr') {
    const p = S.d.prs.find(sameP(x.n.pr));
    if (p) return openPr(S, p);
  }
  if (x.t === 'need' && x.n.ic === 'gone') {
    const l = x.n.ks.filter((k) => placeOf(S.d, k) && !isDone(S.d, k) && !S.d.items[k].who);
    return menu(
      S,
      'Nobody has these now',
      l.slice(0, 9).map((k, i) => [String(i + 1), cut(`${k}  ${S.d.items[k].title}`, 50), placeText(S.d, k)[0], g_]),
      (o) => S.ov.push({ t: 'card', k: l[o - 1], i: 0 }),
      l.length > 9
        ? `And ${l.length - 9} more. f and then w shows them all.`
        : 'enter opens it, and w there gives it to someone.',
    );
  }
  if (x.t === 'need' && x.n.token) return newToken(S);
  if (x.t === 'need' && x.n.folk) return everyone(S, x.n.folk);
  if (x.t === 'need' && x.n.ic === 'fail') return S.ov.push({ t: 'issue', id: x.k });
  if (x.k && S.d.items[x.k]) {
    S.ov.push({ t: 'card', k: x.k, i: 0 });
    if (x.t === 'need' && x.n.ic === 'at') openTalk(S, [x.k]);
    return;
  }
  if (x.t === 'new') return S.ov.push({ t: 'issue', id: x.n.id });
  if (x.t === 'sent') return S.ov.push({ t: 'issue', id: x.s.id, sent: 1 });
  if (x.t === 'epic') return S.ov.push({ t: 'epic', n: x.e.n, i: 0 });
  if (x.t === 'pr') return openPr(S, x.p);
  if (x.t === 'bots') return S.ov.push({ t: 'bots', i: 0 });
  if (x.t === 'vuln' && x.v.item && placeOf(S.d, x.v.item)) return S.ov.push({ t: 'card', k: x.v.item, i: 0 });
  S.toast = 'Details are beside the list';
}
// ---- descriptions ---
const textOf = (S) => {
  const x = here(S);
  return !x
    ? null
    : x.t === 'new'
      ? [x.n.id, x.n.text || '']
      : x.t === 'sent'
        ? [x.s.id, sentOf(S.d, x.s).text || '']
        : x.t === 'epic'
          ? [x.e.n, x.e.text || '', 1]
          : x.k && placeOf(S.d, x.k)
            ? [x.k, S.d.items[x.k].text || '']
            : null;
};
const MEDIA = /!\[[^\]\n]+\]/g,
  bodyOf = (t) =>
    t
      .replace(MEDIA, '')
      .replace(/[ \t]+$/gm, '')
      .replace(/\n{3,}/g, '\n\n')
      .trim(),
  filesOf = (t) => [...new Set(t.match(MEDIA) || [])],
  apart = (body, files) => [body, files.join('\n')].filter(Boolean).join('\n\n');
function dropFile(S, name) {
  // x on a picture or video takes it off the item
  const q = textOf(S),
    x = here(S);
  if (!q || x.t === 'sent' || x.t === 'new' || !q[1].includes(`![${name}]`)) return false;
  S.ov.pop();
  change(S, (d) => {
    const it = q[2] ? findEpic(d, q[0]) : d.items[q[0]];
    it.text = it.text
      .split(`![${name}]`)
      .join('')
      .replace(/\n{3,}/g, '\n\n')
      .trim();
    return `Took ${name} off ${q[0]}`;
  });
  return true;
}
function editText(S) {
  const q = textOf(S),
    x = here(S);
  if (x && x.t === 'sent') {
    S.toast = `${x.s.id} is with team ${x.s.team} now, so they edit it`;
    return;
  }
  if (x && x.t === 'new') {
    S.toast = `${x.n.id} is still in the Inbox. Take it with m first, then you can edit it`;
    return;
  }
  if (!q) return nope(S, 'describe');
  const t = S.org.jira ? bodyOf(q[1]) : q[1];
  S.ov.push({ t: 'edit', id: q[0], epic: q[2], was: t, c: [...t], p: len(t) });
}
function refOf(S, t) {
  // what a number in a text stands for: one of our items, the Inbox, a pull request, or an item of another team
  const d = S.d,
    p = d.prs.find((q) => prName(q) === t);
  if (p) return { p, title: p.title };
  const id = t.toUpperCase(),
    ours = (k) => d.items[k] && (placeOf(d, k) || closedAt(d, k));
  if (/[#!]/.test(t)) return null;
  const k = ours(id) ? id : Object.keys(d.items).find((q) => d.items[q].orig === id && ours(q));
  if (k) return { k, title: d.items[k].title };
  const n = d.news.find((q) => q.id === id);
  if (n) return { n, title: n.title };
  const z = d.sent.find((q) => q.id === id);
  if (z) return { z, title: sentOf(d, z).title };
  const f = farItems(S, id).find((q) => q.id === id);
  if (f) return { team: f.team, title: f.title };
  for (const [team, q] of Object.entries(S.teams))
    if (team !== d.team && q.d.items[id]) return { team, title: q.d.items[id].title };
  return null;
}
function goFar(S, id, team, title) {
  // an item of another team: go there and open it, if you are in that team
  const from = S.d.team,
    w = S.org.jira ? 'board' : 'team';
  if (!yours(S.org).includes(team)) {
    S.toast = `${id} is ${cut(title, 40)}, in ${w} ${team}. You are not in it`;
    return;
  }
  if (S.off) {
    S.toast = NO_LINE;
    return;
  }
  openTeam(S, team);
  if (placeOf(S.d, id) || closedAt(S.d, id)) S.ov.push({ t: 'card', k: id, i: 0 });
  S.toast = `${id} is in ${w} ${team}, so that is open now. S goes back to ${from}`;
}
const goRef = (S, id, o) => {
    if (o.team) goFar(S, id, o.team, o.title);
    else openFound(S, o);
  },
  linkText = (z) => (z.ref ? `${z.name}  ${z.ref.title}` : z.show || z.name);
function copy(S, long, these) {
  // y the number, Y the number and the title
  const x = here(S),
    d = S.d,
    k = (q) => [q, d.items[q].title],
    l =
      these ||
      (S.sel.length && !S.ov.length
        ? S.sel.map(k)
        : !x
          ? []
          : x.t === 'pr' || x.p
            ? [[prName(x.p), x.p.title]]
            : x.t === 'new'
              ? [[x.n.id, x.n.title]]
              : x.t === 'sent'
                ? [[x.s.id, sentOf(d, x.s).title]]
                : x.t === 'epic'
                  ? [[x.e.n, '']]
                  : x.k && d.items[x.k]
                    ? [k(x.k)]
                    : x.k && d.news.some((n) => n.id === x.k)
                      ? [[x.k, d.news.find((n) => n.id === x.k).title]]
                      : []);
  if (!l.length) return nope(S, 'copy');
  S.copy = l.map(([id, t]) => (long && t ? `${id} ${t}` : id)).join(long ? '\n' : ', ');
  S.toast = `Copied ${l.length > 1 ? `${plural(l.length, 'item')}${long ? ' with their titles' : ''}` : cut(S.copy, 80)}`;
  if (!S.ov.length) S.sel = [];
}
const goLink = (S, z) => {
  if (z.ref) return goRef(S, z.name, z.ref);
  if (z.file) return openFile(S, z.file);
  S.open = z.url;
  S.toast = `Opening ${cut(z.name, 60)} in your browser`;
};
function openFile(S, name) {
  // pictures fill the terminal, videos play in a window of their own
  if (!S.files[name]) {
    S.toast = `${cut(name, 40)} isn't attached yet. In the description, ctrl+o attaches a file`;
    return;
  }
  const q = textOf(S),
    all = links(q ? q[1] : '')
      .filter((l) => l.file && S.files[l.file] && !isVideo(l.file))
      .map((l) => l.file);
  S.ov.push(isVideo(name) ? { t: 'win', name } : { t: 'view', name, all: all.includes(name) ? all : [name] });
}
function openLinks(S, i) {
  const q = textOf(S);
  if (!q) return nope(S, 'open');
  const l = links(q[1]);
  if (l[i]) return goLink(S, l[i]);
  if (!l.length) S.toast = `${q[0]} has no links, pictures or videos. d edits the description, where you can add them`;
  else if (l.length === 1) goLink(S, l[0]);
  else
    menu(
      S,
      'Open which one?',
      l.slice(0, 9).map((z, j) => [String(j + 1), cut(z.show || z.name, 50), z.file ? '' : 'link', g_]),
      (o) => goLink(S, l[o - 1]),
    );
}
function epicAt(d, o) {
  const e = findEpic(d, o.n),
    m = epic(d, e).left.length,
    n = links(e.text).length;
  return !o.i && !m ? -n : Math.max(-n, Math.min(o.i, m ? m - 1 : n ? -1 : 0));
}
// The cursor on a card: 0 and up are subtasks (on a subtask, 0 is its item) and then pull requests, below 0 the links of the description above them.
const prFrom = (d, k) => (d.items[k].parent ? 1 : d.items[k].subs.length);
const relFrom = (d, k) => prFrom(d, k) + prsOf(d, k).length;
function cardAt(S, o) {
  const d = S.d,
    it = d.items[o.k],
    n = links(it.text).length,
    low = -n,
    all = relFrom(d, o.k) + Math.min(rels(S, o.k).length, 5),
    high = all ? all - 1 : n ? -1 : 0;
  return !o.i && !all ? low : Math.max(low, Math.min(o.i, high));
}
function rename(S) {
  const x = here(S);
  if (x && x.t === 'sent') {
    S.toast = `${x.s.id} is with team ${x.s.team} now, so they rename it`;
    return;
  }
  if (x && x.t === 'new') {
    S.toast = `${x.n.id} is still in the Inbox. Take it with m first, then you can rename it`;
    return;
  }
  if (x && x.t === 'epic') {
    const old = x.e.n;
    return prompt(
      S,
      'Rename epic',
      (t) => {
        if (t === old) {
          S.toast = 'Nothing changed';
          return;
        }
        if ([...S.d.epics, ...S.d.eold].some((e) => e.n !== old && e.n.toLowerCase() === t.toLowerCase())) {
          S.toast = `There is already an epic called ${t}`;
          return;
        }
        change(S, (d) => {
          d.epics.find((e) => e.n === old).n = t;
          for (const q of [...Object.values(d.items), ...d.news, ...d.sent.map((z) => z.n || {})])
            if (q.epic === old) q.epic = t;
          return `Renamed ${old} to ${t}`;
        });
        for (const o of S.ov) if (o.t === 'epic' && o.n === old) o.n = t;
        if (S.filter) S.filter = S.filter.map((f) => (f.by === 'epic' && f.v === old ? { ...f, v: t } : f));
      },
      { text: old, max: 30, need: 'An epic needs a name' },
    );
  }
  const k = itemHere(S, 'rename');
  if (!k) return;
  const old = S.d.items[k].title;
  prompt(
    S,
    `Rename ${k}`,
    (t) => {
      if (t === old) S.toast = 'Nothing changed';
      else
        change(S, (d) => {
          d.items[k].title = t;
          d.needs.forEach((z) => {
            z.b = z.b.replace(old, () => t);
          });
          return `Renamed ${k}`;
        });
    },
    { text: old, max: Math.max(60, len(old)), need: 'It needs a name' },
  );
}
function vis(c, w) {
  // the lines on screen, as [start, end) in the text
  const out = [];
  let s = 0;
  for (;;) {
    let e = c.indexOf('\n', s);
    if (e < 0) e = c.length;
    while (e - s > w) {
      let b = s + w;
      while (b > s && c[b] !== ' ') b--;
      const n = b > s ? b + 1 : s + w;
      out.push([s, n]);
      s = n;
    }
    out.push([s, e]);
    if (e >= c.length) return out;
    s = e + 1;
  }
}
let CT = 50,
  EW = 81; // CT: how wide text is on an open item. // how wide the text you write is, follows the window
const lineOf = (l, p) => l.findLastIndex((q) => q[0] <= p);
function region(a, b) {
  // which lines of a were changed to get b: [first, end, the new lines]
  a = a ? a.split('\n') : [];
  b = b ? b.split('\n') : [];
  let p = 0,
    q = 0;
  while (p < a.length && p < b.length && a[p] === b[p]) p++;
  while (q < a.length - p && q < b.length - p && a[a.length - 1 - q] === b[b.length - 1 - q]) q++;
  return [p, a.length - q, b.slice(p, b.length - q)];
}
function both(base, x, y) {
  // both changes in one text when they are in different lines, else null
  let a = region(base, x),
    b = region(base, y);
  if (a[0] > b[0] || (a[0] === b[0] && a[1] > b[1])) [a, b] = [b, a];
  if (a[1] > b[0] || (a[0] === b[0] && a[1] === b[1])) return null;
  const l = base ? base.split('\n') : [];
  return [...l.slice(0, a[0]), ...a[2], ...l.slice(a[1], b[0]), ...b[2], ...l.slice(b[1])].join('\n');
}
const textNow = (S, o) => {
  const t = ((o.epic ? findEpic(S.d, o.id) : S.d.items[o.id]) || {}).text || '';
  return S.org.jira ? bodyOf(t) : t;
};
function meanwhile(S, o) {
  // only in the prototype: Mira changes the same text while you write
  if (S.off) {
    S.toast = NO_LINE;
    return;
  }
  const it = o.epic ? findEpic(S.d, o.id) : S.d.items[o.id],
    l = (it.text || '').split('\n');
  l[0] = `${l[0]}${l[0] ? ' ' : ''}${l[0].includes('It has to work on a phone too.') ? 'And on a tablet.' : 'It has to work on a phone too.'}`;
  it.text = l.join('\n');
  o.by = 'Mira';
  if (!o.epic) it.hist = [...(it.hist || []), ['Mira', 'changed the description', cut(l[0], 200), 'now', 1]];
  Object.assign(S, { undo: [], redo: [], wall: "Mira changed something after that, so u can't undo it" });
  S.toast = 'Mira just changed this text too. Keep writing, nothing of yours is lost';
}
function saveText(S, o) {
  if (o.say) return saveNote(S, o);
  const now = textNow(S, o),
    mine = o.c.join('').trimEnd();
  if (now === o.was || mine === o.was || mine === now) return keepText(S, o, mine === o.was ? now : mine);
  const one = both(o.was, now, mine);
  if (one !== null) {
    keepText(S, o, one);
    S.toast = `Saved the description of ${o.id}, together with what ${o.by || 'someone else'} changed`;
    return;
  }
  menu(
    S,
    `${o.by || 'Someone else'} changed the same lines while you wrote`,
    [
      ['m', 'Save mine', 'theirs stays in the history', g_],
      ['t', 'Keep theirs', 'mine is thrown away', g_],
    ],
    (z) => {
      if (z === 'm') keepText(S, o, mine);
      else {
        S.ov = S.ov.filter((q) => q !== o);
        S.toast = `Kept what ${o.by || 'they'} wrote`;
      }
    },
    cut(`Theirs: ${region(o.was, now)[2].join(' ')}`, 84),
  );
}
function keepText(S, o, t) {
  S.ov = S.ov.filter((q) => q !== o);
  if (t === textNow(S, o)) S.toast = 'Nothing changed';
  else
    change(S, (d) => {
      const it = o.epic ? d.epics.find((e) => e.n === o.id) : d.items[o.id],
        fs = filesOf(t);
      it.text = d.org.jira ? apart(bodyOf(t), [...new Set([...filesOf(it.text || ''), ...fs])]) : t;
      return `Saved the description of ${o.id}${d.org.jira && fs.length ? '. Jira shows files under the text, not in it' : ''}`;
    });
}
function insert(o, t) {
  const a = [...t].slice(0, Math.max(0, 5000 - o.c.length));
  o.c.splice(o.p, 0, ...a);
  o.p += a.length;
}
function attach(S, o, f) {
  // puts a picture or video in the description being written
  let name = f.name.replace(/[[\]\n()]/g, '').slice(-60);
  if (/^image\.\w+$/.test(name)) name = name.replace('image', 'picture');
  const dot = name.lastIndexOf('.');
  let use = name;
  for (let i = 2; S.files[use]; i++) use = `${name.slice(0, dot)}-${i}${name.slice(dot)}`;
  S.files[use] = { ...f, name: use };
  if (o.p && o.c[o.p - 1] !== '\n') insert(o, '\n');
  insert(o, `![${use}]\n`);
  S.toast = `Attached ${use}${f.sample ? ". The prototype can't read your disk, so it shows a sample" : ''}`;
}
function onPaste(S, t, files = []) {
  // true when something was pasted
  let o = S.ov[S.ov.length - 1];
  const fs = files.filter((f) => isPicture(f.name) || isVideo(f.name));
  if (!t && fs.length && (!o || ['card', 'issue', 'epic'].includes(o.t)) && textOf(S)) {
    editText(S);
    o = S.ov[S.ov.length - 1];
  }
  if (!o || (o.t !== 'edit' && o.t !== 'prompt')) return false;
  if (!t) {
    if (o.t === 'edit') {
      fs.forEach((f) => attach(S, o, f));
      if (!fs.length && files.length) S.toast = 'Only pictures and videos can be attached';
    }
    return files.length > 0;
  }
  t = t
    .replace(/\r\n?/g, '\n')
    .replace(/\t/g, '  ')
    .replace(/[\x00-\x09\x0b-\x1f\x7f]/g, '');
  if (o.t === 'edit') insert(o, t);
  else {
    const c = [...o.text],
      p = c.length - (o.at || 0);
    c.splice(p, 0, ...[...t.replace(/\n+/g, ' ')].slice(0, Math.max(0, (o.max || 60) - c.length)));
    o.text = c.join('');
    o.i = o.block ? undefined : 0;
  }
  return true;
}
function attachPrompt(S, o) {
  prompt(
    S,
    'Attach',
    (t) => {
      const name = t.split(/[\\/]/).pop();
      if (!isPicture(name) && !isVideo(name)) S.toast = `${cut(name, 40)} isn't a picture or a video`;
      else attach(S, o, { ...FILES[isVideo(name) ? 'invite-walkthrough.mp4' : 'invite-screen.png'], name, sample: 1 });
    },
    { note: 'a path, for example ~/Pictures/login.png' },
  );
}
function editKey(S, o, key, ctrl) {
  const c = o.c,
    l = vis(c, EW),
    i = lineOf(l, o.p),
    col = o.p - l[i][0],
    to = (j) => {
      const q = l[j];
      if (q)
        o.p = Math.min(q[0] + col, j < l.length - 1 && c[q[1] - 1] !== '\n' && l[j + 1][0] === q[1] ? q[1] - 1 : q[1]);
    };
  const back = () => {
      let p = o.p;
      while (p && /\s/.test(c[p - 1])) p--;
      while (p && !/\s/.test(c[p - 1])) p--;
      return p;
    },
    fwd = () => {
      let p = o.p;
      while (p < c.length && !/\s/.test(c[p])) p++;
      while (p < c.length && /\s/.test(c[p])) p++;
      return p;
    };
  if (ctrl && key.toLowerCase() === 's') saveText(S, o);
  else if (key === 'Escape' || (ctrl && key.toLowerCase() === 'x')) {
    if (c.join('').trimEnd() === o.was) S.ov.pop();
    else
      menu(
        S,
        o.say ? 'Send what you wrote?' : 'Save what you wrote?',
        [
          ['s', o.say ? 'Send it' : 'Save it', '', ''],
          ['x', 'Throw it away', '', ''],
        ],
        (z) => {
          if (z === 's') saveText(S, o);
          else {
            S.ov = S.ov.filter((q) => q !== o);
            S.toast = o.say ? 'Nothing sent' : 'The description is as it was';
          }
        },
        'q goes on writing.',
      );
  } else if (ctrl && key.toLowerCase() === 'g' && !o.say) meanwhile(S, o);
  else if (ctrl && key.toLowerCase() === 'o') attachPrompt(S, o);
  else if (ctrl && key.toLowerCase() === 'e') S.toast = 'Would open this text in your own editor, such as Neovim';
  else if (key === 'ArrowLeft') o.p = ctrl ? back() : Math.max(0, o.p - 1);
  else if (key === 'ArrowRight') o.p = ctrl ? fwd() : Math.min(c.length, o.p + 1);
  else if (key === 'ArrowUp') {
    if (i) to(i - 1);
    else o.p = 0;
  } else if (key === 'ArrowDown') {
    if (i < l.length - 1) to(i + 1);
    else o.p = c.length;
  } else if (key === 'Home') o.p = ctrl ? 0 : l[i][0];
  else if (key === 'End') {
    if (ctrl) o.p = c.length;
    else o.p = i < l.length - 1 && l[i + 1][0] === l[i][1] ? l[i][1] - 1 : l[i][1];
  } else if (key === 'Backspace') {
    const p = ctrl ? back() : Math.max(0, o.p - 1);
    c.splice(p, o.p - p);
    o.p = p;
  } else if (key === 'Delete') c.splice(o.p, 1);
  else if (key === 'Enter') insert(o, '\n');
  else if (key === 'Tab') {
    const q = at_(S, o)[0];
    if (q) {
      c.splice(o.p - q[1], q[1]);
      o.p -= q[1];
      insert(o, q[0] + ' ');
    } else insert(o, '  ');
  } else if (len(key) === 1 && !ctrl) insert(o, key);
  else return false;
  return true;
}
function newEpic(S, name, item) {
  // a name, then a date that can be skipped
  name = cut(name, 30);
  if ([...S.d.epics, ...S.d.eold].some((e) => e.n.toLowerCase() === name.toLowerCase())) {
    S.toast = `There is already an epic called ${name}`;
    return;
  }
  change(S, (d) => {
    d.epics.push({ n: name, base: 0, start: d.today, goal: null });
    if (item) d.items[item].epic = name;
    log(d, 'epic', M, 'You', ` added ${cut(name, 22)}`);
    return `Added the epic ${name}${item ? ` with ${item} in it` : ''}`;
  });
  if (!item) {
    S.tab = 3;
    S.pane[3] = 0;
    S.cur['3.0'] = S.d.epics.length - 1;
    S.cur['3.1'] = 0;
  } else goTo(S, item);
  datePrompt(S, name, 1);
}
function datePrompt(S, name, first) {
  // one date is the target. "9 Nov to 29 Jan" sets the start too, "none" takes the target away
  prompt(
    S,
    `Target date for ${name}`,
    (t) => {
      const old = findEpic(S.d, name),
        bad = (q) => {
          S.toast = `Can't read "${cut(q, 20)}" as a date. Press t on Epics and try 29 Jan`;
        };
      if (!t) {
        S.toast = old.goal ? 'Nothing changed' : `${name} has no date yet. t on Epics sets one`;
        return;
      }
      if (/^(none|no|-)$/i.test(t)) {
        change(S, (d) => {
          findEpic(d, name).goal = null;
          return `${name} has no target date now`;
        });
        return;
      }
      const two = t.match(/^(?:from )?(.+?) to (.+)$/i),
        a = two && parseDate(two[1]),
        b = parseDate(two ? two[2] : t);
      if (two && !a) return bad(two[1]);
      if (!b) return bad(two ? two[2] : t);
      if (b < (a || old.start)) {
        S.toast = `${dstr(b)} is before it starts, ${dstr(a || old.start)}. 9 Nov to 29 Jan sets both dates`;
        return;
      }
      change(S, (d) => {
        const e = findEpic(d, name);
        e.goal = b;
        if (a) e.start = a;
        return a ? `${name} runs from ${dstr(a)} to ${dstr(b)}` : `${name} should be done by ${dstr(b)}`;
      });
    },
    { note: first ? '29 Jan, or enter to skip' : '29 Jan, or 9 Nov to 29 Jan, or none', empty: 1 },
  );
}
const KEYS = '123456789acdfghilorstuvwxyz';
function epicMenu(S, id, act, extra) {
  const es = S.d.epics.slice(0, 18);
  menu(S, `Epic for ${id}`, [...es.map((e, i) => [KEYS[i], e.n, '', '']), ...extra], (o) =>
    act(o, es[KEYS.indexOf(o)]),
  );
}
const FOUND = 'Found in',
  NOTE = 'Release note',
  wantsVersion = (S, act, back) => {
    menu(
      S,
      'Found in which version?',
      ['v5.3.1', 'v5.3.0', 'v5.2.0', 'older'].map((v, i) => [String(i + 1), v, '', '']),
      (o) => act({ extra: { [FOUND]: ['v5.3.1', 'v5.3.0', 'v5.2.0', 'older'][o - 1] } }),
      'Your Jira wants this for every bug.',
    );
    S.ov[S.ov.length - 1].back = back;
  };
const wantsNote = (S, k, to) =>
  !!S.org.jira &&
  to === 'review:ship' &&
  spot(S.d, k) !== to &&
  !S.d.items[k].parent &&
  !(S.d.items[k].extra || {})[NOTE];
function askNote(S, ks, act) {
  const back = colsOf(S.d).findIndex(([l]) => l === spot(S.d, ks[0])),
    along = S.tab === 1 && back >= 0 && S.pane[1] !== back;
  if (along) S.pane[1] = back;
  prompt(
    S,
    `Release note for ${ks.length > 1 ? `these ${ks.length}` : ks[0]}`,
    (t) => {
      if (along) S.pane[1] = colsOf(S.d).findIndex(([l]) => l === 'review:ship');
      act(t);
    },
    {
      max: 100,
      note: 'your Jira wants it in Ready to ship',
      need: "Jira doesn't move it there without one. esc goes back",
    },
  );
}
function typeMenu(S) {
  const k = itemHere(S, 'change the type of');
  if (!k) return;
  const it = S.d.items[k];
  if (it.parent) {
    S.toast = `${k} is a subtask of ${it.parent}, and stays one`;
    return;
  }
  menu(
    S,
    `What is ${k}?`,
    [['s', 'Story'], ['b', 'Bug'], ['t', 'Task'], ...(S.org.jira ? [['p', 'Spike']] : [])].map(([q, t]) => [
      q,
      t,
      t.toLowerCase() === it.kind ? 'now' : '',
      G,
    ]),
    (o) => {
      const kind = { s: 'story', b: 'bug', t: 'task', p: 'spike' }[o],
        go = (more) => {
          change(S, (d) => {
            if (d.items[k].kind === kind) return false;
            d.items[k].kind = kind;
            Object.assign(d.items[k], more);
            return `${k} is a ${kind} now`;
          });
          goTo(S, k);
        };
      if (kind === 'bug' && it.kind !== kind && S.org.jira && !(it.extra || {})[FOUND]) wantsVersion(S, go);
      else go();
    },
    S.org.jira ? 'These are the types of your Jira.' : undefined,
  );
}
function unlink(S, k, v) {
  const say = `${k} no longer ${/^(blocked|dupl.*by|clon.*by|test.*by)/.test(v.t) ? `is ${v.t}` : v.t.replace(/^(\w+?)s\b/, '$1')} ${v.id}`;
  if (v.theirs) {
    S.toast = `Team ${v.team} linked this, so they take it away`;
    return;
  }
  change(S, (d) => {
    if (v.v) {
      const it = d.items[v.at || k];
      it.links = it.links.filter((q) => q.id !== v.v.id || q.r !== v.v.r || q.inv !== v.v.inv);
      if (!it.links.length) delete it.links;
      return say;
    }
    const a = v.red ? k : v.id,
      b = v.red ? v.id : k,
      it = d.items[a];
    unwait(it, b);
    unfar(it, b);
    if (blocked(d, a))
      return `${say}, but ${a} is still ${blockedBy(d, a) ? whyBlocked(d, a) : `blocked: ${it.stuck}`}`;
    d.needs = d.needs.filter((n) => n.ic !== 'block' || n.key !== a);
    log(d, 'ok', G, a, ' is no longer blocked');
    return `${a} is no longer blocked`;
  });
}
function linkMenu(S, k) {
  // B: what is linked, and a new link
  const l = rels(S, k),
    why = !isDone(S.d, k) && S.d.items[k].stuck,
    play = far(S.d, k).find((f) => !yours(S.org).includes(f.team)),
    n = l.length + (why ? 1 : 0),
    has = [
      ...(why ? [['1', cut(`blocked: ${why}`, 48), 'take away', R]] : []),
      ...l
        .slice(0, 8)
        .map((v, i) => [
          String(i + 1 + (why ? 1 : 0)),
          cut(`${v.t} ${v.id}  ${v.title}`, 48),
          'take away',
          v.red ? R : g_,
        ]),
    ];
  const kinds = [
    ['b', 'Blocked by', 'an item or a reason', R],
    ['o', 'Blocks', '', ''],
    ['r', 'Relates to', '', ''],
    ['d', 'Duplicates', '', ''],
    ['u', 'Duplicated by', '', ''],
    ['c', 'Clones', '', ''],
    ['l', 'Cloned by', '', ''],
    ...(S.org.jira
      ? [
          ['t', 'Tests', 'your own in Jira', g_],
          ['e', 'Tested by', 'your own in Jira', g_],
        ]
      : []),
  ];
  menu(
    S,
    n ? `Links of ${k}` : `Link ${k}`,
    [...kinds, ...has, ...(play ? [['T', `Team ${play.team} finishes ${play.id}`, 'only in this prototype', g_]] : [])],
    (o) => {
      if (o === 'T') return change(S, (d) => farDone(d, k, play));
      if (+o) {
        if (why && o === '1')
          return change(S, (d) => {
            delete d.items[k].stuck;
            if (blocked(d, k)) return `${k} is still ${whyBlocked(d, k)}`;
            log(d, 'ok', G, k, ' is no longer blocked');
            return `${k} is no longer blocked`;
          });
        return unlink(S, k, l[+o - 1 - (why ? 1 : 0)]);
      }
      if (o === 'b') return blockPrompt(S, k);
      const [rel, inv] = {
        o: ['block', 1],
        r: ['relate', 0],
        d: ['dup', 0],
        u: ['dup', 1],
        c: ['clone', 0],
        l: ['clone', 1],
        t: ['test', 0],
        e: ['test', 1],
      }[o];
      if (rel === 'block' && isDone(S.d, k)) {
        S.toast = `${k} is done, so it doesn't block anything`;
        return;
      }
      S.ov.push({
        t: 'prompt',
        block: k,
        rel,
        inv,
        label: `${k} ${inv && rel !== 'block' ? 'is ' : ''}${REL[rel][inv]}`,
        text: '',
      });
    },
    n > 8 ? 'The card shows the rest.' : 'Only an open "blocked by" shows in red.',
  );
}
function linkTo(S, o) {
  const k = o.block,
    { ks, i } = blockPick(S, o),
    to = ks[i - 1];
  if (!to) {
    S.toast = 'Nothing matches, so nothing is linked';
    return;
  }
  const id = to.id || to,
    t = REL[o.rel][o.inv];
  if (rels(S, k).some((v) => v.id === id && v.t === t)) {
    S.toast = `${k} is linked to ${id} like that already`;
    return;
  }
  if (o.rel === 'block' && !to.id && reaches(S.d, k, id)) {
    S.toast = `${k} is itself waiting for ${id}, so it can't block it`;
    return;
  }
  change(S, (d) => {
    if (o.rel === 'block' && !to.id) {
      d.items[id].waits = [...(d.items[id].waits || []), k];
      log(d, 'block', R, 'You', ` marked ${id} as blocked`);
      return `${id} is blocked by ${k} until that is done`;
    }
    const it = d.items[k];
    it.links = [
      ...(it.links || []),
      { r: o.rel, id, ...(o.inv ? { inv: 1 } : {}), ...(to.id ? { title: to.title, team: to.team } : {}) },
    ];
    return `${k} ${o.inv && o.rel !== 'block' ? 'is ' : ''}${t} ${id}`;
  });
}
function blockPrompt(S, k) {
  if (isDone(S.d, k)) {
    S.toast = `${k} is already done`;
    return;
  }
  S.ov.push({ t: 'prompt', block: k, label: `What blocks ${k}?`, text: '' });
}
function blockPick(S, o) {
  // the items on offer, and which line is chosen: 0 is the written reason
  const n = o.text.trim().match(/^(?:[a-z]+-?)?(\d+)$/i),
    one = n && `${tm(S.d).key}-${n[1]}`,
    ks = results(S, o.text)
      .filter((k) =>
        o.rel
          ? k !== o.block && (o.rel !== 'block' || (placeOf(S.d, k) && !isDone(S.d, k)))
          : placeOf(S.d, k) && !waitsOn(S.d, o.block).includes(k) && k !== o.block && !isDone(S.d, k),
      )
      .sort((a, b) => (b === one) - (a === one)),
    out = farItems(S, o.text).filter((f) => !far(S.d, o.block).some((q) => q.id === f.id)),
    exact = out[0] && out[0].id.toLowerCase() === o.text.trim().toLowerCase(),
    l = exact
      ? [out[0], ...ks.slice(0, 5), ...out.slice(1, 5)]
      : [...ks.slice(0, Math.max(6, 10 - out.length)), ...out].slice(0, 10); // ours, then those of other teams
  if (o.rel) return { ks: l, i: Math.min(Math.max(1, o.i || 1), l.length) };
  return { ks: l, i: Math.min(o.i ?? ((one && l[0] === one) || exact ? 1 : 0), l.length) };
}
function block(S, o) {
  if (o.rel) return linkTo(S, o);
  const k = o.block,
    { ks, i } = blockPick(S, o),
    by = i && ks[i - 1];
  if (!by && [k.toLowerCase(), numOf(k)].includes(o.text.trim().toLowerCase())) {
    S.toast = `${k} can't block itself`;
    return;
  }
  if (by && !by.id) {
    if (reaches(S.d, by, k)) {
      S.toast = `${by} is itself waiting for ${k}, so it can't block it`;
      return;
    }
  }
  const cn = S.org.cn++;
  change(S, (d) => {
    const it = d.items[k],
      flag = d.org.jira && !by;
    if (by && by.id) it.far = [...(it.far || []), by];
    else if (by) it.waits = [...(it.waits || []), by];
    else it.stuck = o.text.trim() || 'no reason given';
    if (flag && o.text.trim())
      it.comments = [...(it.comments || []), { n: cn, who: 'you', t: 'now', text: `Flag added. ${it.stuck}` }];
    log(d, 'block', R, 'You', ` marked ${k} as blocked`);
    return by
      ? `${k} is ${whyBlocked(d, k)} until ${allWaits(d, k).length > 2 ? 'all of them are' : allWaits(d, k).length > 1 ? 'both are' : 'that is'} done`
      : `${k} is blocked: ${it.stuck}${flag ? `. Flagged in Jira${o.text.trim() ? ', with your reason as a comment' : ''}` : ''}`;
  });
}
function newSub(S, id) {
  // one level only: on a subtask this adds a brother
  const up = S.d.items[id].parent || id;
  prompt(S, `New subtask of ${up}`, (t) => {
    let k;
    change(S, (d) => {
      const it = d.items[up];
      k = newKey(d);
      d.items[k] = { kind: 'sub', parent: up, title: t, st: 'todo', who: '', pts: null, epic: '', subs: [] };
      it.subs.push(k);
      log(d, 'sub', M, 'You', ` added ${k} to ${up}`);
      return `Added ${k} to ${up}`;
    });
    const c = S.ov.findLast((o) => o.t === 'card');
    if (c && c.k === up) c.i = S.d.items[up].subs.length - 1;
    else if (!c) {
      goTo(S, k);
    }
    if (here(S)?.k === k) S.toast += '. w gives it to someone';
    else S.toast += c ? '. enter opens it' : `. It is on the card of ${up}`;
  });
}
function newSprint(S, show) {
  // show: open the list of sprints after it
  const no = nextNo(S.d);
  prompt(
    S,
    `Goal for Sprint ${no}`,
    (t) => {
      change(S, (d) => {
        makePlan(d, t);
        log(d, 'sprint', M, 'You', ` planned Sprint ${no}`);
        return `Planned Sprint ${no}, ${span(seq(d, d.plans.length))}. t changes the dates`;
      });
      S.look = S.d.plans.length;
      if (S.tab === 2 && S.pane[2]) S.pane[2] = S.look;
      const o = S.ov.findLast((q) => q.t === 'sprints');
      if (o) o.i = sprintRows(S.d).length - 1;
      else if (show) openSprints(S);
    },
    { note: 'enter to skip', empty: 1 },
  );
}
const pastEnd = (p) => p.end || endBy(p.start, p.weeks * 5);
const sprintRows = (d) => [
  ...d.past.map((p) => ({ past: p, no: p.no, start: p.start, end: pastEnd(p) })),
  ...[...Array(d.plans.length + 1)].map((_, i) => seq(d, i)).slice(d.now.idle ? 1 : 0),
];
const planKeys = (d) => (sprintRows(d).length ? 's and then a' : 's');
const noSprints = (S) => {
  if (!flowing(S.d)) return false;
  S.toast = `${S.d.team} works without sprints. , opens the settings, where you can turn them on`;
  return true;
};
const openSprints = (S) => {
  if (noSprints(S)) return;
  if (!sprintRows(S.d).length) {
    newSprint(S, 1);
    return;
  }
  const l = sprintRows(S.d),
    n = S.pane[2] || (S.d.now.idle ? 1 : 0),
    i = l.findIndex((q) => q.i === n);
  S.ov.push({ t: 'sprints', i: i < 0 ? l.length - 1 : i });
};
function completeMenu(S) {
  // two questions: what happens to unfinished items, and start the next sprint now or later
  const d = S.d,
    no = d.now.no,
    left = ['review', 'prog', 'todo'].flatMap((l) => d[l]),
    next = d.plans[0] ? d.plans[0].no : no + 1,
    s = sprint(d),
    mid = midIn(d),
    foot = `${s.by[3]} of ${s.total} points are done.${mid.length ? ` ${midText(mid.length, pts(d, mid))}.` : ''}`;
  const ask = (keep) => {
    const w = seq(d, 1).weeks,
      sum = (d.plans[0] ? pts(d, d[d.plans[0].id]) : 0) + (keep ? pts(d, left) : 0),
      max = cap(d, w);
    return menu(
      S,
      `Start Sprint ${next} now?`,
      [
        ['y', `Yes, start Sprint ${next}`, '', ''],
        ['n', 'Not yet', 'the board stays empty', g_],
      ],
      (o) => complete(S, keep, o === 'y'),
      `It starts with ${sum} points${sum > max ? `, more than the usual ${max}` : ''}.`,
    );
  };
  if (!left.length) return ask(true);
  menu(
    S,
    `Complete Sprint ${no}`,
    [
      ['n', `Take ${plural(left.length, 'unfinished item')} to Sprint ${next}`, `${pts(d, left)} pts`, g_],
      ['b', 'Put them back in the backlog', '', ''],
    ],
    (o) => ask(o === 'n'),
    foot,
  );
}
function sprintsOff(S) {
  // the running sprint is closed as it is, and everything on the board stays there
  change(S, (d) => {
    const w = d.now,
      back = d.plans.flatMap((p) => d[p.id]);
    if (!w.idle) {
      const s = sprint(d);
      d.past.push({
        no: w.no,
        start: w.start,
        end: Math.max(w.start, d.today),
        weeks: Math.max(1, w.day) / 5,
        done: s.by[3],
        total: s.total,
        mid: [midIn(d).length, pts(d, midIn(d))],
        goal: w.goal,
        items: ['done', 'review', 'prog', 'todo'].flatMap((l) =>
          d[l].map((k) => ({ k, title: d.items[k].title, pts: d.items[k].pts, done: l === 'done' ? 1 : 0 })),
        ),
      });
    }
    for (const p of d.plans) delete d[p.id];
    d.plans = [];
    d.backlog.unshift(...back);
    for (const k in d.items) delete d.items[k].was;
    const on = isWork(d.today) ? d.today : nextWork(d.today);
    d.set = { ...d.set, flow: 1 };
    d.now = { no: w.no, goal: '', weeks: 2, day: 1, start: on };
    log(d, 'flag', G, 'You', ' turned sprints off');
    return `${d.team} works without sprints now. The board keeps running${back.length ? `, and ${plural(back.length, 'planned item')} went back to the backlog` : ''}`;
  });
  S.look = 1;
  S.pane[2] = 0;
}
function sprintsOn(S) {
  // what is on the board becomes the first sprint
  change(S, (d) => {
    const no = d.past.reduce((n, p) => Math.max(n, p.no), 0),
      on = ['todo', 'prog', 'review'].some((l) => d[l].length),
      last = d.past[d.past.length - 1],
      from = Math.max(isWork(d.today) ? d.today : nextWork(d.today), last ? nextWork(pastEnd(last)) : 0);
    d.set = { ...d.set, flow: 0 };
    d.old.push(...d.done);
    d.done = [];
    d.now = on
      ? { no: no + 1, goal: '', weeks: setOf(d).weeks, day: 1, start: from }
      : {
          no,
          goal: '',
          weeks: 2,
          day: 1,
          start: last ? last.start : day(12, 14),
          ...(last ? { end: pastEnd(last) } : {}),
          idle: true,
        };
    if (on) d.today = Math.max(d.today, from);
    log(d, 'run', M, 'You', ' turned sprints on');
    return on
      ? `${d.team} works in sprints again. What is on the board is Sprint ${no + 1}, ${span(seq(d, 0))}`
      : `${d.team} works in sprints again. s on Backlog plans one`;
  });
}
function complete(S, keep, go) {
  change(S, (d) => {
    const s = sprint(d),
      was = d.now,
      day0 = d.today;
    for (const k of d.done)
      for (const c of d.items[k].subs)
        if (d.items[c].st !== 'done') {
          d.items[c].st = 'done';
          finish(d, c);
        }
    d.past.push({
      no: was.no,
      start: was.start,
      end: seq(d, 0).end,
      weeks: s.days / 5,
      done: s.by[3],
      total: s.total,
      mid: [midIn(d).length, pts(d, midIn(d))],
      goal: was.goal,
      items: ['done', 'review', 'prog', 'todo'].flatMap((l) =>
        d[l].map((k) => ({ k, title: d.items[k].title, pts: d.items[k].pts, done: l === 'done' ? 1 : 0 })),
      ),
    });
    d.old.push(...d.done);
    if (keep && !d.plans.length && ['review', 'prog', 'todo'].some((l) => d[l].length)) makePlan(d, '');
    const left = ['prog', 'review', 'todo'].flatMap((l) =>
      d[l].map((k) => {
        if (keep) d.items[k].was = l;
        return k;
      }),
    );
    d[keep && left.length ? d.plans[0].id : 'backlog'].unshift(...left);
    for (const l of NOW) d[l] = [];
    d.now = { ...was, idle: true };
    log(d, 'flag', G, 'You', ` completed Sprint ${was.no}`);
    const n = seq(d, 1).no;
    if (go) {
      begin(d);
      return `Sprint ${was.no} is complete, Sprint ${n} has started${moved(d, day0)}`;
    }
    return `Sprint ${was.no} is complete. The board is empty until you start Sprint ${n}`;
  });
  S.ov = [];
  S.look = 1;
  S.pane[2] = 0;
  S.pane[1] = 0;
  S.cur = {};
  if (go) S.tab = 1;
}
const moved = (d, was) => (d.today === was ? '' : `. The sample calendar moved to ${dstr(d.today)}`);
function makePlan(d, goal) {
  const no = nextNo(d),
    id = 's' + no;
  d.plans.push({ id, no, goal, weeks: setOf(d).weeks });
  d[id] = [];
  return no;
}
function begin(d) {
  // the first planned sprint starts; items that were already under way keep their column
  if (!d.plans.length) makePlan(d, '');
  const q = seq(d, 1),
    p = d.plans.shift();
  for (const k of d[p.id]) {
    const it = d.items[k];
    d[it.was || 'todo'].push(k);
  }
  delete d[p.id];
  for (const k in d.items) delete d.items[k].was;
  const w = d.past[d.past.length - 1];
  if (w && pastEnd(w) >= q.start) w.end = q.start - DAY; // it was completed early
  d.today = Math.max(d.today, q.start);
  d.now = {
    no: p.no,
    goal: p.goal,
    days: q.days,
    start: q.start,
    end: q.end,
    day: Math.max(1, workdays(q.start, d.today)),
  };
  log(d, 'run', M, 'You', ` started Sprint ${p.no}`);
}
// What people type for the dates: "28 Dec to 8 Jan", "28 Dec, 2 weeks", "today, 10 days", "to 8 Jan", "3 weeks" or only a start
function readDates(d, t) {
  const at = (q) => (/^(today|now)$/i.test(q) ? d.today : /^tomorrow$/i.test(q) ? d.today + DAY : parseDate(q)),
    bad = (q) => ({ bad: `Can't read "${cut(q, 20)}" as a date. Try 28 Dec to 8 Jan, or 28 Dec, 2 weeks` }),
    v = {};
  t = plainDates(t.trim().replace(/^from /i, ''));
  const l = t.match(/^(.*?)[,\s]*(?:\bfor )?\b(\d{1,3}) ?(w|wks?|weeks?|d|days?|workdays?)?$/i),
    two = t.match(/^(.*?) ?(?:\bto\b|\buntil\b|-|–) ?(.+)$/i);
  if (l && (l[3] || /^\d{1,2}$/.test(t))) {
    v.days = +l[2] * (/^(d|wo)/i.test(l[3] || '') ? 1 : 5);
    if (l[1]) {
      v.start = at(l[1].trim());
      if (!v.start) return bad(l[1]);
    }
  } else if (two) {
    v.end = at(two[2]);
    if (!v.end) return bad(two[2]);
    if (two[1]) {
      v.start = at(two[1]);
      if (!v.start) return bad(two[1]);
    }
  } else {
    v.start = at(t);
    if (!v.start) return bad(t);
  }
  return v;
}
function setDates(d, i, v) {
  // puts them on sprint i and returns what is wrong with them, if anything
  const q = seq(d, i),
    p = i ? d.plans[i - 1] : d.now,
    before = i
      ? i === 1 && d.now.idle
        ? null
        : seq(d, i - 1)
      : d.past.length
        ? { no: d.past[d.past.length - 1].no, end: pastEnd(d.past[d.past.length - 1]) }
        : null,
    start = v.start || q.start;
  if (v.start && before && v.start <= before.end)
    return `Sprint ${before.no} ${i ? 'runs' : 'ran'} until ${dstr(before.end)}. This one can start on ${dstr(nextWork(before.end))} at the earliest`;
  if (v.start && i && !before && v.start < d.today)
    return `${dstr(v.start)} has passed. It can start today at the earliest`;
  if (!i && start > d.today) return "This sprint is already running, so it can't start later than today";
  const end = v.end || (v.days === 0 ? 0 : endBy(start, v.days || q.days)),
    n = workdays(start, end);
  if (end < start) return `It would end before it starts, on ${dstr(start)}`;
  if (!n) return 'There is no workday in it';
  if (n > 130) return 'That is longer than half a year';
  if (!i && end < d.today) return `${dstr(end)} has passed. x completes the sprint`;
  p.start = start;
  delete p.weeks;
  if (v.end) {
    p.end = v.end;
    delete p.days;
  } else {
    p.days = v.days || q.days;
    delete p.end;
  }
  if (!i) d.now.day = Math.max(1, Math.min(workdays(start, d.today), n));
  return '';
}
function sprintDates(S, q) {
  const now = `${span(q)}, ${lenText(q.days)}`,
    look = (t) => {
      if (!t.trim()) return 'like 28 Dec to 8 Jan, or 28 Dec, 2 weeks';
      const v = readDates(S.d, t);
      if (v.bad) return '28 Dec to 8 Jan, or 28 Dec, 2 weeks';
      const d = JSON.parse(JSON.stringify(S.d));
      d.org = S.org;
      const no = setDates(d, q.i, v);
      if (no) return 'not possible';
      const z = seq(d, q.i);
      return `${span(z)}, ${lenText(z.days)}`;
    };
  prompt(
    S,
    `Dates of Sprint ${q.no}`,
    (t, o) => {
      if (!t) {
        S.toast = `Nothing changed. Sprint ${q.no} is ${now}`;
        return;
      }
      const v = readDates(S.d, t);
      let no = v.bad;
      if (!no)
        change(S, (e) => {
          const was = e.plans[q.i] && seq(e, q.i + 1).start;
          no = setDates(e, q.i, v);
          if (no) return false;
          const z = seq(e, q.i),
            n = e.plans[q.i] && seq(e, q.i + 1);
          return `Sprint ${q.no} is ${span(z)} now, ${lenText(z.days)}${n && n.start !== was ? `. Sprint ${n.no} moves along and starts ${dstr(n.start)}` : ''}`;
        });
      if (no) {
        S.toast = no;
        S.ov.push(o);
      }
    },
    { note: look, empty: 1, max: 40 },
  );
}
function sprintKey(S, o, key) {
  const d = S.d,
    l = sprintRows(d);
  o.i = Math.max(0, Math.min(o.i, l.length - 1));
  const q = l[o.i],
    set = (f) => change(S, (e) => f(q.i ? e.plans[q.i - 1] : e.now, e));
  if (key === 'q' || key === 'Escape') S.ov.pop();
  else if (key === 'j' || key === 'k') o.i = Math.max(0, Math.min(o.i + (key === 'j' ? 1 : -1), l.length - 1));
  else if (key === 'a') newSprint(S);
  else if (key === 'u') undo(S);
  else if (key === 'U') redo(S);
  else if (key === 'g') o.i = 0;
  else if (key === 'G') o.i = l.length - 1;
  else if (key === 's') {
    if (!d.now.idle)
      S.toast = q.i
        ? `Complete Sprint ${d.now.no} first, then this one can start`
        : q.past
          ? `Sprint ${q.no} is over`
          : `Sprint ${q.no} is already running`;
    else if (!d.plans.length) S.toast = 'No sprint is planned. a plans one';
    else if (q.i > 1) S.toast = `Sprint ${d.plans[0].no} comes first`;
    else {
      change(S, (e) => {
        const was = e.today;
        begin(e);
        return `Sprint ${e.now.no} has started${moved(e, was)}`;
      });
      S.ov = [];
      S.tab = 1;
      S.pane[1] = 0;
      S.pane[2] = 0;
      S.look = 1;
      S.cur = {};
    }
  } else if (!['Enter', 'r', 't', 'x'].includes(key)) return false;
  else if (q.past && key === 'Enter') S.ov.push({ t: 'past', no: q.no, i: 0 });
  else if (q.past) S.toast = `Sprint ${q.no} is over, so it can't change`;
  else if (key === 'Enter') {
    S.ov = [];
    if (q.i) {
      S.tab = 2;
      S.look = S.pane[2] = q.i;
    } else S.tab = 1;
  } else if (key === 'r')
    prompt(
      S,
      `Goal for Sprint ${q.no}`,
      (t) =>
        set((p) => {
          p.goal = t;
          return `Sprint ${q.no}: ${t || 'no goal'}`;
        }),
      { text: q.i ? q.p.goal : d.now.goal, empty: 1 },
    );
  else if (key === 't') sprintDates(S, q);
  else if (key === 'x') {
    if (!q.i) completeMenu(S);
    else {
      const n = d[q.p.id].length;
      change(S, (e) => {
        e.backlog.unshift(...e[q.p.id]);
        delete e[q.p.id];
        e.plans.splice(q.i - 1, 1);
        return `Deleted Sprint ${q.no}${n ? `. Its ${plural(n, 'item')} went back to the backlog` : ''}. u brings it back`;
      });
      S.look = look(S);
      S.pane[2] = Math.min(S.pane[2], S.d.plans.length);
    }
  }
  return true;
}
function addPrompt(S) {
  const card = S.ov.findLast((o) => o.t === 'card'),
    open = S.ov.findLast((o) => o.t === 'epic');
  if (card) return newSub(S, card.k);
  const ep = S.tab === 3 && S.d.epics.length ? S.d.epics[at(S, 0)].n : '',
    to =
      S.tab === 1 && !S.d.now.idle
        ? colsOf(S.d)[S.pane[1]][0]
        : S.tab < 2
          ? open_(S.d)
          : S.tab === 2 && S.pane[2]
            ? side(S.d)[S.pane[2] - 1]
            : 'backlog',
    x = here(S),
    under = x && x.k && S.d.items[x.k] && placeOf(S.d, x.k) ? x.k : null;
  prompt(
    S,
    'New',
    (t, o) => {
      if (o.kind === 'epic') return newEpic(S, t);
      if (o.kind === 'subtask') {
        newSub(S, under);
        const q = S.ov.pop();
        return q.act(t);
      }
      let k;
      const make = (more) => {
        change(S, (d) => {
          k = newKey(d);
          d.items[k] = {
            kind: o.kind,
            ...more,
            title: t,
            pts: null,
            epic: ep,
            who: to === 'todo' || to === 'prog' ? 'you' : '',
            subs: [],
          };
          put(d, k, to, true);
          log(d, 'plus', B, 'You', ` added ${k}`);
          return `Added ${k} to ${isNow(to) ? (flowing(d) ? toText(d, to).replace(/^to do/, 'To do') : 'this sprint') : toText(d, to)}. ${open ? 'enter opens it' : 'p gives it points, d a description, r renames it'}`;
        });
        if (S.filter && !listOf(S).some((z) => z.k === k) && !open) {
          S.filter = null;
          S.toast += '. The filter is off, or you would not see it';
        }
        goTo(S, k);
        if (open)
          open.i = epic(
            S.d,
            S.d.epics.find((e) => e.n === open.n),
          ).left.indexOf(k);
      };
      if (S.org.jira && o.kind === 'bug') wantsVersion(S, make, () => S.ov.push(o));
      else make();
    },
    { kind: S.tab === 4 ? 'bug' : S.tab === 3 && S.pane[3] === 0 && !open ? 'epic' : 'story', under },
  );
}
function filterMenu(S) {
  if (S.tab === 5) {
    S.toast = 'Filters are for items. They work on every other tab';
    return;
  }
  const allRepos = [
    ...new Set(['prog', 'review', 'todo', 'done', 'backlog'].flatMap((l) => S.d[l]).flatMap((k) => reposOf(S.d, k))),
  ];
  const tags = [
    ...new Set(
      Object.keys(S.d.items)
        .filter((k) => placeOf(S.d, k))
        .flatMap((k) => S.d.items[k].labels || []),
    ),
  ].sort();
  const o = [
    ['e', 'Everything', '', '', null],
    ...(S.tab ? [['m', 'Mine', '', '', { by: 'who', v: 'you' }]] : []),
    [
      'b',
      'Blocked',
      plural(
        Object.keys(S.d.items)
          .filter((k) => placeOf(S.d, k))
          .filter((k) => blocked(S.d, k)).length,
        'item',
      ),
      g_,
      { by: 'blocked' },
    ],
    [
      'u',
      'Late, or due in a week',
      plural(
        Object.keys(S.d.items).filter((k) => placeOf(S.d, k) && passes({ ...S, filter: [{ by: 'due' }] }, k)).length,
        'item',
      ),
      g_,
      { by: 'due' },
    ],
    ['v', 'High and highest priority', '', '', { by: 'pri' }],
    ['B', 'Bugs', '', '', { by: 'kind', v: 'bug' }],
    ['F', 'What you follow', '', '', { by: 'fol' }],
    ...(tags.length ? [['L', 'A label', 'type to find', g_, 'label']] : []),
    ['w', 'Nobody has it', '', '', { by: 'none', v: 'who' }],
    ['y', 'No epic', '', '', { by: 'none', v: 'epic' }],
    ['z', 'No repository', '', '', { by: 'none', v: 'repo' }],
    ...(S.tab && tm(S.d).people.length > 5 ? [['0', 'Any other person', 'type to find', g_, 'who']] : []),
    ...(allRepos.length > 5 ? [['t', 'Any other repository', 'type to find', g_, 'repo']] : []),
    ...(S.tab ? tm(S.d).people.slice(1, 5) : []).map((p, i) => [String(i + 1), p, 'person', g_, { by: 'who', v: p }]),
    ...allRepos.slice(0, 5).map((r, i) => [String(i + 5), r, 'repository', g_, { by: 'repo', v: r }]),
    ...S.d.epics.slice(0, 13).map((e, i) => ['acdfghilnoprs'[i], e.n, 'epic', g_, { by: 'epic', v: e.n }]),
  ];
  const has = (f) => !!f && !!S.filter && S.filter.some(sameF(f));
  o.forEach((q) => {
    if (has(q[4])) {
      q[2] = 'on, takes it off';
      q[3] = G;
    }
  });
  const show = (f) => {
    S.filter = !f ? null : has(f) ? S.filter.filter((q) => !sameF(f)(q)) : [...(S.filter || []), f];
    if (S.filter && !S.filter.length) S.filter = null;
    S.toast = S.filter ? `Showing ${filterText(S.filter)}. f adds another, f e shows everything` : 'Showing everything';
  };
  menu(S, 'Show', o, (l) => {
    const f = o.find((x) => x[0] === l)[4];
    if (f === 'who') picker(S, 'Whose items?', tm(S.d).people, (v) => show({ by: 'who', v }));
    else if (f === 'label') picker(S, 'Which label?', tags, (v) => show({ by: 'label', v }));
    else if (f === 'repo') picker(S, 'Which repository?', [...allRepos].sort(), (v) => show({ by: 'repo', v }));
    else show(f);
  });
}
const plainDates = (t) =>
  t.replace(/\b\d{4}-(\d\d)-(\d\d)\b/g, (q, m, n) => (MON[m - 1] ? `${+n} ${MON[m - 1]} ${q.slice(0, 4)}` : q)); // 2027-01-04 works too
function parseDate(t) {
  t = plainDates(t);
  const m =
    t.trim().match(/^(\d{1,2})\.? *([a-z]{3})/i) ||
    (t.trim().match(/^([a-z]{3})[a-z]* *(\d{1,2})/i) || []).map((x, i, a) => (i ? a[3 - i] : x));
  const mo = MON.findIndex((x) => x.toLowerCase() === (m[2] || '').toLowerCase());
  return mo < 0 || !+m[1] || +m[1] > new Date(Date.UTC(2027, mo + 1, 0)).getUTCDate()
    ? null
    : /\b20\d\d$/.test(t.trim())
      ? Date.UTC(+t.trim().slice(-4), mo, +m[1])
      : day(mo + 1, +m[1]);
}
function command(S, t) {
  t = t.trim().toLowerCase();
  const i = TABS.findIndex((x) => x.toLowerCase() === t),
    n = t.match(/^(?:([a-z]+)-?)?(\d+)$/),
    no = n && (!n[1] || n[1].toUpperCase() === tm(S.d).key) && `${tm(S.d).key}-${n[2]}`;
  if (i >= 0) {
    S.tab = i;
    S.view = 0;
  } else if (n && S.d.items[no] && (placeOf(S.d, no) || closedAt(S.d, no))) S.ov.push({ t: 'card', k: no, i: 0 });
  else if (/\d$/.test(t) && !/\s/.test(t) && numbered(S, t)) openFound(S, numbered(S, t));
  else if (t === 'inbox' || t === 'sent') {
    S.tab = 4;
    S.filter = null;
    S.cur['4.0'] = t === 'sent' ? S.d.news.length : 0;
  } else if (t === 'sprints') {
    S.tab = 2;
    openSprints(S);
  } else if (t === GOTO[3] && !ships(S.org))
    S.toast = 'Forgejo keeps no list of deployments. Repositories shows the latest releases';
  else if (t === GOTO[2] && !scans(S.org))
    S.toast =
      S.org.git === 'GitLab'
        ? 'GitLab lists vulnerabilities only on its Ultimate plan, and acme has another one'
        : 'Forgejo has no list of vulnerabilities, so there is nothing to show';
  else if (GOTO.includes(t)) {
    S.tab = 5;
    S.view = GOTO.indexOf(t) + 1;
  } else if (t === 'undo') undo(S);
  else if (t === 'redo') redo(S);
  else if (t === 'help') S.ov.push({ t: 'help' });
  else if (t === 'teamselect' || t === 'lazyagile teamselect') pickTeam(S);
  else if (t === 'teams') S.ov.push({ t: 'admin', i: 0 });
  else if (t === 'settings') S.ov.push({ t: 'settings', i: 0 });
  else if (t === 'people') S.ov.push({ t: 'people', i: 0 });
  else if (t === 'closed') S.ov.push({ t: 'closed', kind: 'items', i: 0 });
  else if (t === 'welcome') S.ov.push({ t: 'hello', i: 0 });
  else if (t === 'jira') {
    startJira(S);
    S.toast = 'Connected to Jira. :own goes back to your own server, only in this prototype';
  } else if (t === 'own') {
    Object.assign(S, start({ focus: S.focus, tab: S.tab }));
    S.toast = 'On your own server. :jira connects to Jira instead, only in this prototype';
  } else if (t === 'github') joinGitHub(S);
  else if (t === 'signout' || t === 'sign out' || t === 'logout') signOut(S);
  else if (t === 'everyone') everyone(S);
  else if (t === 'setup') S.ov.push({ t: 'setup', i: 0 });
  else if (t === 'offline' || t === 'online') {
    S.off = t === 'offline' ? 1 : 0;
    S.toast = S.off
      ? 'The connection is gone. :online brings it back, only in this prototype'
      : 'Connected again, and everything is up to date';
  } else if (t === 'notify') play(S);
  else if (t === 'away') whileAway(S);
  else if (t === 'overnight') {
    if (S.timer) {
      S.timer.from -= 17 * 36e5;
      S.toast = 'The timer ran all night. T on the item stops it';
    } else S.toast = 'No timer is running. T on an item starts one';
  } else if (t === 'status' || t === 'lazyagile status') S.ov.push({ t: 'shell' });
  else if (t === 'reset') Object.assign(S, start({ focus: S.focus, toast: 'Sample data is back to the start' }));
  else if (/^(q|q!|wq|quit|x)$/.test(t)) S.toast = 'You found the exit, but a prototype has nowhere to go';
  else if (/^w$/.test(t)) S.toast = 'Nothing to save: every change is live at once';
  else if (t) S.toast = `No command called ${cut(t, 30)}`;
}
const swap = (S, from, to) => {
  if (!from.length) {
    const x = to && here(S),
      z = x && x.t === 'sent' ? x.s : null;
    S.toast = !to
      ? 'Nothing to redo'
      : z && z.st === 'taken'
        ? `Team ${z.team} has already taken ${z.id}, so that can't be undone`
        : z && !S.wall
          ? `Nothing to undo. x takes ${z.id} back`
          : S.wall || 'Nothing to undo';
    return;
  }
  (to ? S.redo : S.undo).push(JSON.stringify(S.d));
  S.d = JSON.parse(from.pop());
  S.d.org = S.org;
  S.toast = `${to ? 'Undone' : 'Done again'}${to ? '. U brings it back' : ''}`;
};
const undo = (S) => swap(S, S.undo, 1),
  redo = (S) => swap(S, S.redo, 0);
function found(S, q) {
  // what / lists: items, then epics, the Inbox and what we sent. A whole number comes first
  const d = S.d,
    t = q.trim().toLowerCase(),
    w = t.split(/\s+/),
    has = (z) => w.every((x) => z.toLowerCase().includes(x)),
    top = (id) => (id.toLowerCase() === t || (/^\d+$/.test(t) && numOf(id.replace('#', '-')) === t) ? 0 : 1);
  const f = refOf(S, q.trim()),
    far = f && f.team ? [{ id: q.trim().toUpperCase(), far: f }] : [];
  return [
    ...far,
    ...results(S, q).map((k) => ({ id: k, k })),
    ...[...d.epics, ...d.eold].filter((e) => has(`${e.n} epic`)).map((e) => ({ id: e.n, e })),
    ...d.news.filter((n) => has(`${n.id} ${n.title} ${n.from} inbox`)).map((n) => ({ id: n.id, n })),
    ...d.sent.filter((z) => has(`${z.id} ${sentOf(d, z).title} ${z.team} sent`)).map((z) => ({ id: z.id, z })),
    ...d.prs
      .filter((p) => has(`${p.repo} #${p.n} ${p.title} ${prBy(d, p)} ${p.who} pull request`))
      .map((p) => ({ id: prName(p), p })),
  ]
    .filter((o, i, l) => l.findIndex((p) => p.id === o.id) === i)
    .sort((a, b) => top(a.id) - top(b.id));
}
const GOTO = ['prs', 'repos', 'vulnerabilities', 'deployments'],
  numbered = (S, t) => found(S, t).find((o) => !o.e && numOf(o.id.replace('#', '-')) === t.match(/\d+$/)[0]);
const openFound = (S, o) =>
  o.far
    ? goFar(S, o.id, o.far.team, o.far.title)
    : o.p
      ? openPr(S, o.p)
      : S.ov.push(
          o.k
            ? { t: 'card', k: o.k, i: 0 }
            : o.e
              ? { t: 'epic', n: o.e.n, i: 0 }
              : o.n
                ? { t: 'issue', id: o.n.id }
                : { t: 'issue', id: o.z.id, sent: 1 },
        );
function results(S, q) {
  q = q.trim().toLowerCase();
  const w = q.split(/\s+/),
    deep = new Set(),
    more = (it) =>
      `${it.kind === 'sub' ? 'subtask' : it.kind} ${PRIO[prioOf(it)][0]} ${it.text || ''} ${(it.comments || []).map((c) => c.text).join(' ')}`.toLowerCase();
  /* matches in the text come after the rest */ const at = (k) => {
    const i = lists(S.d).indexOf(placeOf(S.d, k));
    return i < 0 ? 99 : i;
  };
  return Object.keys(S.d.items)
    .filter((k) => placeOf(S.d, k) || closedAt(S.d, k))
    .filter((k) => {
      const it = S.d.items[k],
        s = `${k} ${it.title} ${epicOf(S.d, k)} ${it.who} ${reposOf(S.d, k).join(' ')}`.toLowerCase();
      return (
        w.every((x) => s.includes(x)) ||
        (q.length > 2 && w.every((x) => `${s} ${more(it)}`.includes(x)) && !!deep.add(k))
      );
    })
    .sort((a, b) => deep.has(a) - deep.has(b) || at(a) - at(b));
}

function onKey(S, key, ctrl) {
  const had = new Set(S.d.needs.map((n) => n.a)),
    team = S.d.team,
    back = 'uU'.includes(key),
    kept = S.off
      ? {
          ...S,
          ov: S.ov.map((o) => ({ ...o })),
          cur: { ...S.cur },
          pane: [...S.pane],
          undo: [...S.undo],
          redo: [...S.redo],
          sel: [...S.sel],
          teams: { ...S.teams },
        }
      : null,
    was = kept && [JSON.stringify(S.d), JSON.stringify(S.org)];
  S.bubble = null;
  const t0 = S.timer && !back && S.timer.team === team && running(S.d, S.timer.k),
    did = keyed(S, key, ctrl);
  if (t0 && S.timer && S.d.team === team && !running(S.d, S.timer.k) && !(S.off && kept)) endTimer(S);
  if (kept && S.off && (JSON.stringify(S.d) !== was[0] || JSON.stringify(S.org) !== was[1])) {
    Object.assign(S, kept);
    S.org = JSON.parse(was[1]);
    S.d = JSON.parse(was[0]);
    S.d.org = S.org;
    S.toast = NO_LINE;
    return true;
  } // whatever was being typed is still there
  const n =
    S.d.team === team &&
    !back &&
    S.tell !== 'none' &&
    S.d.needs.find((q) => !had.has(q.a) && (S.tell === 'all' || q.ic === 'at' || q.nudge));
  if (n) S.bubble = { a: n.a, b: n.b };
  return did;
}
function keyed(S, key, ctrl) {
  REF = (t) => refOf(S, t);
  const tab = S.tab,
    f = S.filter,
    team = S.d.team;
  let did = onKey_(S, key, ctrl);
  S.sel =
    S.tab !== tab || S.filter !== f || S.d.team !== team ? [] : S.sel.filter((k) => S.d.items[k] && placeOf(S.d, k));
  if (!did && len(key) === 1 && !ctrl) {
    const o = S.ov[S.ov.length - 1];
    S.toast =
      o && o.t === 'issue' && 'wptbaABA'.includes(key)
        ? `That works once ${o.sent ? `it is back with you` : `you have taken ${o.id}. m takes it`}`
        : `${key === ' ' ? 'space' : key} does nothing here`;
    did = true;
  }
  S.ov = S.ov.filter(
    (o) =>
      (o.t !== 'time' || S.d.items[o.k]) &&
      (o.t !== 'card' || placeOf(S.d, o.k) || (S.d.items[o.k] && closedAt(S.d, o.k))) &&
      (o.t !== 'issue' || S.d[o.sent ? 'sent' : 'news'].some((n) => n.id === o.id)) &&
      (o.t !== 'talk' || notes(S.d, o.id, o.epic).length) &&
      (o.t !== 'sprints' || sprintRows(S.d).length) &&
      (o.t !== 'epic' || findEpic(S.d, o.n)) &&
      (!o.link || S.d.prs.some(sameP(o.link))) &&
      (o.t !== 'pr' || S.d.prs.some(sameP(o.at))),
  ); // undo can take away an open item
  for (const o of S.ov) if (o.t === 'talk') o.i = Math.max(0, Math.min(o.i, notes(S.d, o.id, o.epic).length - 1));
  for (const o of S.ov)
    if (o.t === 'card' && S.d.needs.some((n) => n.fol && n.key === o.k))
      S.d.needs = S.d.needs.filter((n) => !n.fol || n.key !== o.k);
  S.look = look(S);
  S.pane[2] = Math.min(S.pane[2], side(S.d).length);
  return did;
}
function onKey_(S, key, ctrl) {
  // changes S; true when the key meant something
  const ARROW = { ArrowDown: 'j', ArrowUp: 'k', ArrowLeft: 'h', ArrowRight: 'l' },
    top = S.ov[S.ov.length - 1];
  S.toast = '';
  if (ctrl && key === '[') {
    key = 'Escape';
    ctrl = false;
  }
  if (top && top.t === 'edit') return editKey(S, top, key, ctrl);
  if (ctrl && 'nj'.includes(key)) key = 'ArrowDown';
  else if (ctrl && 'pk'.includes(key)) key = 'ArrowUp';
  else if (ctrl && !'du'.includes(key) && !(top && top.t === 'prompt' && /^Arrow[LR]/.test(key))) return false;
  if (top && top.t === 'prompt') {
    if (key === 'Escape' || (key === 'Backspace' && !top.text)) S.ov.pop();
    else if (
      !top.find &&
      !top.block &&
      !top.repo &&
      !top.link &&
      !top.pick &&
      ['ArrowLeft', 'ArrowRight', 'Home', 'End', 'Delete'].includes(key)
    ) {
      const c = [...top.text],
        n = c.length,
        p = n - (top.at || 0),
        back = c
          .slice(0, p)
          .join('')
          .replace(/\S*\s*$/, ''),
        fwd = c
          .slice(p)
          .join('')
          .replace(/^\S*\s*/, '');
      if (key === 'Delete') {
        c.splice(p, 1);
        top.text = c.join('');
        top.at = Math.max(0, n - p - 1);
      } else
        top.at =
          key === 'Home'
            ? n
            : key === 'End'
              ? 0
              : key === 'ArrowLeft'
                ? ctrl
                  ? n - len(back)
                  : Math.min(n, n - p + 1)
                : ctrl
                  ? len(fwd)
                  : Math.max(0, n - p - 1);
    } else if (key === 'Backspace') {
      const c = [...top.text],
        p = c.length - (top.at || 0);
      if (p) c.splice(p - 1, 1);
      top.text = c.join('');
      top.i = top.block ? undefined : 0;
    } else if (key === 'Enter' && top.need && !top.text.trim()) S.toast = top.need;
    else if (key === 'Enter') {
      if (top.repo && !repoHits(S, top).length) {
        S.toast = 'No repository you can push to matches that';
        return true;
      }
      if (top.pick && !pickHits(top).length) {
        S.toast = 'Nothing matches';
        return true;
      }
      S.ov.pop();
      if (top.pick) top.act(pickHits(top)[top.i || 0]);
      else if (top.link) linkDo(S, top.link, linkHits(S, top)[top.i || 0]);
      else if (top.repo) branchDo(S, top.repo, repoHits(S, top)[top.i || 0]);
      else if (top.block) block(S, top);
      else if (top.find) {
        const o = found(S, top.text)[top.i || 0];
        if (o) openFound(S, o);
      } else if (top.text.trim() || top.empty) top.act(top.text.trim(), top);
    } else if (key === 'Tab' && top.kind) {
      const ks = [...kindsOf(S.org), ...(top.under ? ['subtask'] : []), 'epic'];
      top.kind = ks[(ks.indexOf(top.kind) + 1) % ks.length];
    } else if (top.block && (key === 'ArrowDown' || key === 'ArrowUp')) {
      const p = blockPick(S, top);
      top.i = Math.max(0, Math.min(p.i + (key === 'ArrowDown' ? 1 : -1), p.ks.length));
    } else if (top.repo && (key === 'ArrowDown' || key === 'ArrowUp'))
      top.i = Math.max(0, Math.min((top.i || 0) + (key === 'ArrowDown' ? 1 : -1), repoHits(S, top).length - 1));
    else if (top.pick && (key === 'ArrowDown' || key === 'ArrowUp'))
      top.i = Math.max(0, Math.min((top.i || 0) + (key === 'ArrowDown' ? 1 : -1), pickHits(top).length - 1));
    else if (top.link && (key === 'ArrowDown' || key === 'ArrowUp'))
      top.i = Math.max(0, Math.min((top.i || 0) + (key === 'ArrowDown' ? 1 : -1), linkHits(S, top).length - 1));
    else if (top.find && (key === 'ArrowDown' || key === 'ArrowUp'))
      top.i = Math.max(
        0,
        Math.min((top.i || 0) + (key === 'ArrowDown' ? 1 : -1), Math.min(11, found(S, top.text).length - 1)),
      );
    else if (len(key) === 1 && !ctrl) {
      if (len(top.text) < (top.max || 60)) {
        const c = [...top.text];
        c.splice(c.length - (top.at || 0), 0, key);
        top.text = c.join('');
      }
      top.i = top.block ? undefined : 0;
    } else return false;
    return true;
  }
  key = ARROW[key] || key;
  if (top && top.t === 'menu') {
    const o = top.opts.find((x) => x[0] === key);
    if (o) {
      S.ov.pop();
      top.act(o[0]);
    } else if (key === 'j' || key === 'k') top.i = (top.i + (key === 'j' ? 1 : -1) + top.opts.length) % top.opts.length;
    else if (key === 'Enter') {
      S.ov.pop();
      top.act(top.opts[top.i][0]);
    } else if (key === 'q' || key === 'Escape') {
      S.ov.pop();
      if (top.back) top.back();
    } else return false;
    return true;
  }
  if (top && top.t === 'help' && ['j', 'k', 'ArrowDown', 'ArrowUp', 'g', 'G'].includes(key)) {
    top.i =
      key === 'g' ? 0 : key === 'G' ? 99 : Math.max(0, (top.i || 0) + (key === 'j' || key === 'ArrowDown' ? 1 : -1));
    return true;
  }
  if (top && (top.t === 'help' || top.t === 'shell')) {
    if (['q', 'Escape', '?', 'Enter'].includes(key)) S.ov.pop();
    return true;
  }
  if (top && top.t === 'sprints') return sprintKey(S, top, key);
  if (top && top.t === 'hello') return helloKey(S, top, key);
  if (top && top.t === 'teams') {
    const l = myTeams(S),
      n = l.length;
    if (key === 'j' || key === 'k') top.i = (top.i + (key === 'j' ? 1 : n - 1)) % n;
    else if (key === 'Enter' || (+key >= 1 && +key <= n)) {
      const t = l[key === 'Enter' ? top.i : key - 1],
        w = waitIn(S, t);
      openTeam(S, t);
      if (w && S.d.team === t) {
        S.tab = 0;
        S.pane[0] = 1;
      }
    } else if (key === 'a') addTeam(S);
    else if (key === 'e') S.ov.push({ t: 'admin', i: 0 });
    else if (key === 'q' || key === 'Escape') S.ov.pop();
    else return false;
    return true;
  }
  if (top && !ctrl && (key === 'y' || key === 'Y') && ['talk', 'time'].includes(top.t)) {
    copy(S, key === 'Y');
    return true;
  }
  const KEYED = {
    time: timeKey,
    folk: folkKey,
    none: noneKey,
    setup: setupKey,
    closed: closedKey,
    bots: botKey,
    settings: settingKey,
    people: peopleKey,
  };
  if (top && KEYED[top.t]) return ctrl ? false : KEYED[top.t](S, top, key);
  if (top && (top.t === 'hist' || top.t === 'past')) {
    const l = top.t === 'hist' ? histAll(S.d, top.k) : S.d.past.find((p) => p.no === top.no).items || [],
      go = (i) => {
        top.i = Math.max(0, Math.min(i, l.length - 1));
      };
    if (key === 'q' || key === 'Escape' || (key === 'h' && top.t === 'hist')) S.ov.pop();
    else if (key === 'j') go(top.i + 1);
    else if (key === 'k') go(top.i - 1);
    else if (key === 'g') go(0);
    else if (key === 'G') go(l.length);
    else if (key === 'Enter' && top.t === 'past' && l[top.i]) {
      const k = l[top.i].k;
      if (S.d.items[k] && (placeOf(S.d, k) || closedAt(S.d, k))) S.ov.push({ t: 'card', k, i: 0 });
      else S.toast = `The prototype has no card for ${k}`;
    } else return false;
    return true;
  }
  if (top && top.t === 'talk') return ctrl ? false : talkKey(S, top, key);
  if (top && top.t === 'admin') return adminKey(S, top, key);
  if (top && top.t === 'crew') return crewKey(S, top, key);
  if (top && (top.t === 'view' || top.t === 'win')) {
    if (key === 'q' || key === 'Escape') S.ov.pop();
    else if (top.t === 'view' && 'hjkl'.includes(key)) {
      const n = top.all.length,
        i = top.all.indexOf(top.name);
      top.name = top.all[(i + ('jl'.includes(key) ? 1 : n - 1)) % n];
    } else if (top.t === 'view' && key === 'o') S.ov.push({ t: 'win', name: top.name });
    else if (key === 'x' && S.ov[S.ov.length - 2]?.t !== 'view') return dropFile(S, top.name);
    else return false;
    return true;
  }
  if (!ctrl && !S.pend && (key === 'y' || key === 'Y') && (!top || ['card', 'issue', 'epic', 'pr'].includes(top.t))) {
    copy(S, key === 'Y');
    return true;
  }
  if (top && top.t === 'issue') {
    const n = links(textOf(S)[1]).length;
    if (key === 'q' || key === 'Escape') {
      S.ov.pop();
      return true;
    }
    if (key === 'j' || key === 'k') {
      top.i = Math.max(0, Math.min((top.i || 0) + (key === 'j' ? 1 : -1), n - 1));
      return true;
    }
    if (key === 'Enter') {
      if (n) openLinks(S, Math.min(top.i || 0, n - 1));
      else S.toast = top.sent ? 'x takes it back' : 'm decides where it goes';
      return true;
    }
    if (ctrl || !(top.sent ? 'mdorxTDSuUcC?' : 'mdoreixuUcC?').includes(key)) return false;
  }
  if (top && top.t === 'epic') {
    const e = findEpic(S.d, top.n),
      left = epic(S.d, e).left,
      n = links(e.text).length;
    top.i = epicAt(S.d, top);
    if (key === 'q' || key === 'Escape') {
      S.ov.pop();
      return true;
    }
    if (key === 'j' || key === 'k') {
      top.i += key === 'j' ? 1 : -1;
      if (top.i === 0 && !left.length) top.i = -1;
      top.i = epicAt(S.d, top);
      return true;
    }
    if (key === 'Enter') {
      if (top.i < 0) openLinks(S, top.i + n);
      else if (left[top.i]) S.ov.push({ t: 'card', k: left[top.i], i: 0 });
      else S.toast = 'Nothing in it yet. a adds the first item';
      return true;
    }
    if (oldEpic(S.d, top.n) && 'drtyaw'.includes(key)) {
      S.toast = `${top.n} is finished. x opens it again`;
      return true;
    }
    if (ctrl || !'dortyauUcwx?'.includes(key)) return false;
  }
  if (top && top.t === 'pr') {
    const p = S.d.prs.find(sameP(top.at));
    if (key === 'q' || key === 'Escape') {
      S.ov.pop();
      return true;
    }
    if (ctrl) return false;
    if (key === 'Enter') {
      if (!p.item || !S.d.items[p.item]) S.toast = 'It has no item yet. e picks one';
      else {
        const b = S.ov[S.ov.length - 2];
        if (b && b.k === p.item) S.ov.pop();
        else S.ov.push({ t: 'card', k: p.item, i: 0 });
      }
      return true;
    }
    if (prKey(S, p, key)) return true;
    if (!'cuU?'.includes(key)) return false;
  }
  if (top && top.t === 'card') {
    const it = S.d.items[top.k],
      subs = it.subs;
    if (key === 'q' || key === 'Escape') {
      S.ov.pop();
      return true;
    }
    top.i = cardAt(S, top);
    if (key === 'Enter' && top.i < 0) {
      openLinks(S, top.i + links(it.text).length);
      return true;
    }
    if (key === 'Enter') {
      const p = firstPr(S.d, top.k)[top.i - prFrom(S.d, top.k)],
        v = rels(S, top.k)[top.i - relFrom(S.d, top.k)];
      if (p) openPr(S, p);
      else if (v) {
        if (!v.team && S.d.items[v.id]) S.ov.push({ t: 'card', k: v.id, i: 0 });
        else if (v.team) goFar(S, v.id, v.team, v.title || (farItems(S, v.id)[0] || {}).title || 'an item');
        else S.toast = `${v.id} belongs to ${relText(S, v)}. S goes there`;
      } else if (it.parent) {
        S.ov.pop();
        const b = S.ov[S.ov.length - 1];
        if (!b || b.k !== it.parent)
          S.ov.push({ t: 'card', k: it.parent, i: S.d.items[it.parent].subs.indexOf(top.k) });
      } else if (subs[top.i]) S.ov.push({ t: 'card', k: subs[top.i], i: 0 });
      else S.toast = 'No subtasks yet. a adds one';
      return true;
    }
    if (key === 'j' || key === 'k') {
      top.i += key === 'j' ? 1 : -1;
      if (top.i === 0 && !relFrom(S.d, top.k) && !rels(S, top.k).length) top.i = -1;
      top.i = cardAt(S, top);
      return true;
    }
    if (key === 'h' && !ctrl) {
      S.ov.push({ t: 'hist', k: top.k, i: histAll(S.d, top.k).length - 1 });
      return true;
    }
    if (!placeOf(S.d, top.k) && !'couU?'.includes(key)) {
      const c = closedAt(S.d, top.k);
      if (key === 'x') reopen(S, c);
      else S.toast = `${top.k} is closed. x reopens it`;
      return true;
    }
    if (key === 'J' || key === 'K') {
      const o = top.i + (key === 'J' ? 1 : -1);
      if (subs[top.i] && subs[o]) {
        change(S, (d) => {
          const q = d.items[top.k].subs;
          [q[top.i], q[o]] = [q[o], q[top.i]];
        });
        top.i = o;
      }
      return true;
    }
    if (key === ' ') {
      const k = subs[top.i];
      if (k) move(S, k, S.d.items[k].st === 'done' ? 'todo' : 'done');
      return true;
    }
    if ((key === 'd' || key === 'o') && !ctrl) {
      key === 'd' ? editText(S) : openLinks(S);
      return true;
    }
    if (key === 'r' && !ctrl) {
      rename(S);
      return true;
    }
    if (key === 'A') key = 'a';
    if (!'mpewabBxuUcitDTWF?'.includes(key)) return false;
  }
  const n = listOf(S).length,
    set = (i) => {
      S.cur[slot(S)] = Math.max(0, Math.min(i, n - 1));
      if (S.tab === 3 && S.pane[3] === 0) S.cur['3.1'] = 0;
    };
  if (S.pend === 'g') {
    S.pend = '';
    if (key === 's') {
      otherRun(S);
      return true;
    }
    if (key === 'g') return (set(0), true);
    if (key === 't') {
      S.tab = (S.tab + 1) % 6;
      return true;
    }
    if (key === 'T') {
      S.tab = (S.tab + 5) % 6;
      return true;
    }
  }
  if (/^[1-6]$/.test(key)) {
    if (S.tab === 5 && key === '6') S.view = 0;
    S.tab = +key - 1;
    return true;
  }
  const panes = [3, colsOf(S.d).length, 1 + S.d.plans.length, 2, 1, 1][S.tab],
    x = here(S);
  if (S.tab === 5 && !top) {
    const vs = viewsOf(S.org),
      vi = Math.max(0, vs.indexOf(S.view));
    if ('hl'.includes(key) && !ctrl && tm(S.d).repos.length) {
      S.view = vs[Math.max(0, Math.min(vi + (key === 'l' ? 1 : -1), vs.length - 1))];
      return true;
    }
    if (key === 'Tab') {
      S.view = vs[(vi + 1) % vs.length];
      return true;
    }
    if (key === 'a' && !ctrl && (S.view === 2 || !tm(S.d).repos.length)) {
      addRepo(S);
      return true;
    }
    if (key === 'x' && !ctrl && x && x.t === 'repo') {
      hideRepo(S, x.r.n);
      return true;
    }
    if ((key === 'q' || key === 'Escape') && S.view) {
      S.view = 0;
      return true;
    }
    if (x && x.t === 'pr' && !ctrl && prKey(S, x.p, key)) return true;
    if (key === 'o' && x) {
      S.toast = `Would open ${x.t === 'bots' ? 'these updates' : x.r ? x.r.n : x.v.name} on GitHub in your browser`;
      return true;
    }
    if (x && x.t === 'vuln') {
      const v = x.v,
        live = (d) => d.vulns.find((q) => q.name === v.name),
        drop = (d) => {
          d.vulns = d.vulns.filter((q) => q.name !== v.name);
        };
      if (key === 'M') {
        if (!v.ready) S.toast = `No fix for ${v.name} is ready to merge`;
        else
          menu(
            S,
            `Merge ${v.ready > 1 ? `the ${v.ready} fixes` : 'the fix'} for ${v.name}?`,
            [['y', v.ready > 1 ? 'Yes, merge them' : 'Yes, merge it', '', '']],
            () => {
              change(S, (d) => {
                const q = live(d),
                  k = q.item;
                let end = '';
                q.repos.slice(0, q.ready).forEach((r) => {
                  d.wait[r] = (d.wait[r] || 0) + 1;
                });
                const r = q.ready;
                q.repos = q.repos.slice(r);
                q.ready = 0;
                if (!q.repos.length) {
                  drop(d);
                  if (k && placeOf(d, k) && !isDone(d, k)) {
                    put(d, k, d.now.idle ? 'old' : 'done', true);
                    end = `. That was the last one, so ${k} is done${finish(d, k)}`;
                  }
                }
                return `Merged ${plural(r, 'fix').replace('fixs', 'fixes')} for ${v.name}${q.repos.length ? `. ${q.repos.join(', ')} still ${q.repos.length > 1 ? 'need' : 'needs'} one` : end}`;
              });
              final(S, `${v.ready > 1 ? 'The fixes are' : 'The fix is'} merged`);
            },
            `${v.repos.slice(0, v.ready).join(', ')}. u can't undo a merge.`,
          );
        return true;
      }
      if (key === 'a') {
        if (v.item && placeOf(S.d, v.item)) {
          S.ov.push({ t: 'card', k: v.item, i: 0 });
          S.toast = `${v.item} is already there for ${v.name}`;
          return true;
        }
        change(S, (d) => {
          const k = newKey(d);
          live(d).item = k;
          d.items[k] = {
            kind: 'bug',
            title: `Update ${v.name} in ${v.repos[v.repos.length - 1]}`,
            pts: null,
            epic: '',
            src: v.repos[v.repos.length - 1],
            who: '',
            subs: [],
            pri: { critical: 1, high: 2, medium: 3, low: 4 }[v.sev],
          };
          put(d, k, 'backlog', true);
          live(d).on = k;
          log(d, 'bug', R, 'You', ` added ${k}`);
          return `Made ${k} in the backlog`;
        });
        return true;
      }
      if (key === 'w') {
        whoMenu(S, `Who fixes ${v.name}?`, (p) =>
          change(S, (d) => {
            const q = live(d);
            q.on = p;
            if (q.item && placeOf(d, q.item) && !isDone(d, q.item)) d.items[q.item].who = p;
            return p ? `${p === 'you' ? 'You fix' : p + ' fixes'} ${v.name}` : `Nobody is on ${v.name}`;
          }),
        );
        return true;
      }
      if (key === 'x') {
        prompt(
          S,
          `Why accept the risk in ${v.name}?`,
          (t) =>
            change(S, (d) => {
              drop(d);
              d.risks.unshift({ v, why: t, who: 'You', t: 'now' });
              return `Accepted the risk in ${v.name}. C shows accepted risks`;
            }),
          { max: 100, need: 'Say why, so others can see it later' },
        );
        return true;
      }
    }
  }
  if (!top && S.sel.length && !ctrl) {
    if (PICKED.includes(key)) {
      several(S, key);
      return true;
    }
    if (key === 'q' || key === 'Escape') {
      S.sel = [];
      S.toast = 'Nothing is selected any more';
      return true;
    }
    if ('drctbBAJKTW'.includes(key)) {
      S.toast = `${key} works on one item, and ${S.sel.length} ${S.sel.length > 1 ? 'are' : 'is'} selected. q lets go of ${S.sel.length > 1 ? 'them' : 'it'}`;
      return true;
    }
  }
  if (key === 'v' && !top) {
    if (S.tab === 5) S.toast = 'v selects items, so it works on the other tabs';
    else if (S.tab === 3 && S.pane[3] === 0) S.toast = 'v selects items. l goes to the items of this epic';
    else pick(S);
    return true;
  }
  switch (key) {
    case 'j':
      set(at(S) + 1);
      return true;
    case 'k':
      set(at(S) - 1);
      return true;
    case 'g':
      S.pend = 'g';
      return true;
    case 'G':
      set(n - 1);
      return true;
    case 'd':
      if (ctrl) set(at(S) + 8);
      else editText(S);
      return true;
    case 'o':
      openLinks(S);
      return true;
    case 'r':
      if (S.tab === 5 && !top) return false;
      rename(S);
      return true;
    case 'h':
    case 'l':
      if (S.tab === 2) {
        const p = S.pane[2];
        if (key === 'h') S.pane[2] = Math.max(0, p - 1);
        else if (flowing(S.d)) S.pane[2] = 1;
        else if (!S.d.plans.length) S.toast = `No sprint is planned. ${planKeys(S.d)} plans one`;
        else if (p === S.d.plans.length) S.toast = 'That is the last planned sprint. s and then a plans another';
        else S.pane[2] = p ? p + 1 : look(S);
        if (S.pane[2]) S.look = S.pane[2];
        return true;
      }
      if (key === 'h') S.pane[S.tab] = Math.max(0, S.pane[S.tab] - 1);
      else S.pane[S.tab] = Math.min(panes - 1, S.pane[S.tab] + 1);
      return true;
    case 'Tab':
      if (S.tab === 2) {
        S.pane[2] = S.pane[2] || !side(S.d).length ? 0 : look(S);
        return true;
      }
      S.pane[S.tab] = (S.pane[S.tab] + 1) % panes;
      return true;
    case 'H':
    case 'L': {
      const k = itemHere(S, 'carry'),
        step = key === 'L' ? 1 : -1;
      if (!k) return true;
      if (S.tab === 1) {
        const cols = colsOf(S.d),
          sub = !!S.d.items[k].parent,
          p = (sub ? cols.findIndex(([l]) => l === spot(S.d, k)) : S.pane[1]) + step;
        if (cols[p]) {
          if (!sub) S.pane[1] = p;
          move(S, k, cols[p][0]);
        }
      } else if (S.tab === 2) {
        const p = S.pane[2],
          to = p ? p + step : step > 0 ? look(S) : -1,
          q = side(S.d)[to - 1];
        if (to === 0) move(S, k, 'backlog', true);
        else if (q) move(S, k, q, false);
        else if (flowing(S.d)) {
          if (step > 0) S.toast = 'It is on the board already. 2 opens the board';
        } else if (step > 0) S.toast = 'No sprint is planned after this one. s and then a plans one';
      } else S.toast = 'H and L carry items on Board and Backlog';
      return true;
    }
    case 'J':
    case 'K': {
      const step = key === 'J' ? 1 : -1,
        i = at(S),
        l = listOf(S),
        a = l[i],
        own = (z) => S.tab !== 1 || !S.d.items[z.k].parent,
        b = S.tab === 1 ? (step > 0 ? l.slice(i + 1).find(own) : l.slice(0, i).findLast(own)) : l[i + step];
      if (S.tab === 3 && S.pane[3] === 0) {
        if (b) {
          change(S, (d) => {
            [d.epics[i], d.epics[i + step]] = [d.epics[i + step], d.epics[i]];
          });
          S.cur['3.0'] = i + step;
        }
        return true;
      }
      if (S.tab !== 1 && S.tab !== 2) {
        S.toast = 'J and K change the order on Board, Backlog and Epics';
        return true;
      }
      if (a && !own(a)) {
        const o = l[i + step];
        if (o && S.d.items[o.k].parent === S.d.items[a.k].parent) {
          change(S, (d) => {
            const q = d.items[d.items[a.k].parent].subs,
              m = q.indexOf(a.k);
            q.splice(q.indexOf(o.k), 0, ...q.splice(m, 1));
          });
          goTo(S, a.k);
        }
        return true;
      }
      if (a && b) {
        change(S, (d) => {
          const q = d[placeOf(d, a.k)],
            m = q.indexOf(a.k),
            o = q.indexOf(b.k);
          q.splice(m, 1);
          q.splice(o, 0, a.k);
        });
        goTo(S, a.k);
      }
      return true;
    }
    case 'Enter':
      openHere(S);
      return true;
    case 'm':
      moveMenu(S);
      return true;
    case 'a':
      addPrompt(S);
      return true;
    case 'f':
      filterMenu(S);
      return true;
    case 'F': {
      if (S.tab === 5 && !top) return false;
      if (x && x.t === 'epic') {
        S.toast = 'You follow items, not epics';
        return true;
      }
      const k = itemHere(S, 'follow');
      if (k) follow(S, [k]);
      return true;
    }
    case 'c':
      openTalk(S);
      return true;
    case 'C':
      S.ov.push({ t: 'closed', kind: closedKind(S), i: 0 });
      return true;
    case ',':
      S.ov.push({ t: 'settings', i: 0 });
      return true;
    case 'S':
      pickTeam(S);
      return true;
    case 's':
      if (S.tab !== 2) {
        S.toast = 'Sprints are on Backlog. 3 and then s opens them';
        return true;
      }
      openSprints(S);
      return true;
    case 'A': {
      const k = itemHere(S, 'add a subtask to');
      if (k) newSub(S, k);
      return true;
    }
    case 'z': {
      if (S.tab !== 1) {
        S.toast = 'z hides the subtasks on Board';
        return true;
      }
      const on = here(S);
      S.fold = !S.fold;
      if (on) goTo(S, on.k);
      S.toast = S.fold ? 'Subtasks are hidden on the board. z shows them' : 'Each card shows its subtasks again';
      return true;
    }
    case '/':
      S.ov.push({ t: 'prompt', find: 1, label: 'Find', text: '', i: 0 });
      return true;
    case ':':
      prompt(S, ':', (t) => command(S, t), {
        note: 'board, 142, inbox, sprints, settings, people, closed, teams, jira, own, reset, q',
      });
      return true;
    case '?':
      S.ov.push({ t: 'help' });
      return true;
    case 'u':
      if (ctrl) set(at(S) - 8);
      else undo(S);
      return true;
    case 'U':
      redo(S);
      return true;
    case 'p': {
      const k = itemHere(S, 'estimate');
      if (k && S.d.items[k].parent) S.toast = `Points stay on ${S.d.items[k].parent}, so work isn't counted twice`;
      else if (k && hours(S.d)) hoursPrompt(S, [k]);
      else if (k)
        menu(S, `Points for ${k}`, pointOpts(S.d), (o) => {
          if (o === 't') o = 13;
          change(S, (d) => {
            d.items[k].pts = +o || null;
            return +o ? `${k} is ${plural(+o, 'point')}` : `${k} has no points`;
          });
          goTo(S, k);
        });
      return true;
    }
    case 'e': {
      if (x && x.t === 'new') {
        epicMenu(
          S,
          x.n.id,
          (o, e) =>
            change(S, (d) => {
              d.news.find((q) => q.id === x.n.id).epic = e ? e.n : '';
              return e ? `${x.n.id} is part of ${e.n}` : `${x.n.id} has no epic`;
            }),
          [['0', 'None', '', '']],
        );
        return true;
      }
      const k = itemHere(S, 'link');
      if (k && S.d.items[k].parent)
        S.toast = `It follows ${S.d.items[k].parent}, which is ${epicOf(S.d, k) ? 'in ' + epicOf(S.d, k) : 'in no epic'}`;
      else if (k)
        epicMenu(
          S,
          k,
          (o, e) => {
            if (o === 'n') return prompt(S, 'New epic', (t) => newEpic(S, t, k));
            change(S, (d) => {
              d.items[k].epic = e ? e.n : '';
              return e ? `${k} is part of ${e.n}` : `${k} has no epic`;
            });
            goTo(S, k);
          },
          [
            ['0', 'None', '', ''],
            ['n', 'New epic', '', ''],
          ],
        );
      return true;
    }
    case 'B': {
      const k = itemHere(S, 'link');
      if (k) linkMenu(S, k);
      return true;
    }
    case 'w': {
      if (x && x.t === 'epic') {
        const n = x.e.n;
        whoMenu(S, `Who owns ${n}?`, (p) =>
          change(S, (d) => {
            d.epics.find((q) => q.n === n).who = p;
            return p ? `${p === 'you' ? 'You own' : p + ' owns'} ${n}` : `Nobody owns ${n}`;
          }),
        );
        return true;
      }
      const k = itemHere(S, 'assign');
      if (k)
        whoMenu(S, `Who takes ${k}?`, (p) => {
          change(S, (d) => {
            d.items[k].who = p;
            return p ? `${p === 'you' ? 'You have' : p + ' has'} ${k}` : `Nobody has ${k}`;
          });
          goTo(S, k);
        });
      return true;
    }
    case 'b': {
      const k = itemHere(S, 'branch from');
      if (k) branchPick(S, k);
      return true;
    }
    case 'x': {
      if (x && x.t === 'need') {
        change(S, (d) => {
          if (x.n.due) d.hush = { ...d.hush, [x.n.key]: hushOf(d, d.items[x.n.key]) };
          else d.needs = d.needs.filter((q) => q.a !== x.n.a);
          return 'Cleared. u brings it back';
        });
        return true;
      }
      if (x && x.t === 'new') {
        refuse(S, x.n);
        return true;
      }
      if (x && x.t === 'sent') {
        callBack(S, x.s);
        return true;
      }
      if (x && x.t === 'epic') {
        epicEnd(S, x.e);
        return true;
      }
      if (x && x.t === 'feed') {
        S.toast = x.k
          ? `Live only tells what happened. enter opens ${x.k}, and x closes it there`
          : 'Live only tells what happened';
        return true;
      }
      const k = itemHere(S, 'close');
      if (k) shut(S, k);
      return true;
    }
    case 'W': {
      const k = itemHere(S, 'log time on');
      if (k) S.ov.push({ t: 'time', k, i: 99 });
      return true;
    }
    case 'T':
    case 'D':
      if (x && x.t === 'sent') {
        answer(S, x.s, key === 'T');
        return true;
      }
      if (S.tab === 5 && !top) return false;
      if (key === 'T') {
        const k = itemHere(S, 'time');
        if (k) timer(S, k);
        return true;
      }
      if (x && x.t === 'new') S.toast = `Take ${x.n.id} first, then it can have a due date`;
      else {
        const k = itemHere(S, 'set a date for');
        if (k) duePrompt(S, [k]);
      }
      return true;
    case 'i':
      if (S.tab === 5 && !top) return false;
      if (x && x.k && x.t !== 'new' && !itemHere(S, 'rate')) return true;
      if (x && (x.t === 'new' || x.k)) {
        const id = x.t === 'new' ? x.n.id : x.k,
          of = (d) => (x.t === 'new' ? d.news.find((z) => z.id === id) : d.items[id]);
        prioMenu(S, `Priority of ${id}`, prioOf(of(S.d)), (p) => {
          if (prioOf(of(S.d)) === p) {
            S.toast = 'Nothing changed';
            return;
          }
          change(S, (d) => {
            of(d).pri = p;
            return `${id} has priority ${PRIO[p][0]} now`;
          });
          if (x.k) goTo(S, x.k);
        });
        return true;
      }
      return false;
    case 't':
      if (S.tab === 3) {
        const e = S.d.epics[at(S, 0)];
        if (x && x.k) return (typeMenu(S), true);
        if (e) datePrompt(S, e.n);
        return true;
      }
      if (S.tab === 5 && !top) return false;
      typeMenu(S);
      return true;
    case 'q':
    case 'Escape':
      if (S.filter) {
        S.filter = null;
        S.toast = 'Showing everything';
      } else if (S.pane[S.tab] && S.tab !== 1) S.pane[S.tab] = 0;
      return true;
  }
  return false;
}

// ---- shared drawing ---------------------------------------------------------------------------
function head(g, S) {
  const big = g.w >= 120,
    full = g.w >= 76;
  let x;
  g.seq(
    big ? 2 : 1,
    0,
    [I.run, M],
    ' ',
    ...(full ? [['lazyagile', '', 1]] : []),
    ...(big ? ['   ', [tm(S.d).everyone ? 'acme' : `acme / ${S.d.team}`, g_]] : []),
  );
  x = big ? 40 : full ? 16 : 4;
  const count = [needsOf(S.d).length, 0, 0, 0, S.d.news.length, 0]; // what waits for you, and for the team
  TABS.forEach((t, i) => {
    const on = i === S.tab,
      bg = on ? 'black' : '';
    x =
      g.seq(
        x,
        0,
        [` ${i + 1} `, on ? M : g_, on, bg],
        [full || on ? t + ' ' : '', on ? '' : g_, on, bg],
        ...(count[i] ? [[`${count[i]} `, Y, 1, bg]] : []),
      ) + (big ? 1 : 0);
  });
  if (!S.org.jira)
    g.right(
      big ? g.R : g.w - 1,
      0,
      ...(g.w >= 100 && !big ? [[S.d.team + '   ', g_]] : []),
      [I.user + ' ', G],
      [g.w >= 100 ? `${tm(S.d).online} online` : String(tm(S.d).online), g_],
    );
}
let MARKED = []; // the selected items, for the lists that render() draws
const hints = (g, y, s, x = 2) => {
  let l = s.split(', ');
  const all = l[l.length - 1] === '? all keys',
    wide = () => l.reduce((n, h) => n + len(h) + 3, x - 3);
  while (all && l.length > 1 && wide() > g.w - 1) l.splice(-2, 1);
  (g.keys = g.keys || new Set()).add(y);
  for (const h of l) {
    const i = h.indexOf(' ');
    x = g.seq(x, y, [h.slice(0, i), M, 1], [h.slice(i), g_]) + 3;
  }
};
function status(g, S) {
  const y = g.h - 1,
    x = here(S),
    top = S.ov[S.ov.length - 1],
    n = listOf(S).length,
    dev = S.tab === 5;
  g.fill(0, y, g.w, 'black');
  if (S.toast) g.put(2, y - 1, cut(S.toast, g.w - 4), Y);
  if (top && top.t === 'prompt') {
    const mode = top.find
        ? 'FIND'
        : top.block
          ? top.rel
            ? 'LINK'
            : 'BLOCKED'
          : top.repo
            ? 'BRANCH'
            : top.link
              ? 'LINK'
              : top.label === ':'
                ? 'COMMAND'
                : 'INSERT',
      label =
        top.label === ':'
          ? ':'
          : top.kind === 'subtask'
            ? `New subtask of ${S.d.items[top.under].parent || top.under}: `
            : top.kind
              ? `New ${top.kind}: `
              : top.find
                ? '/'
                : top.block || top.repo || top.link
                  ? top.label + ' '
                  : `${top.label}: `;
    const e = g.seq(
        0,
        y,
        [` ${mode} `, 'black', 1, 'yellow'],
        '  ',
        [label, g_],
        [
          top.hide
            ? '·'.repeat(Math.min(len(top.text), 40))
            : tail([...top.text].slice(0, len(top.text) - (top.at || 0)).join(''), g.w - 14 - len(label)),
          '',
          1,
        ],
      ),
      rest = top.hide ? [] : [...top.text].slice(len(top.text) - (top.at || 0));
    if (rest.length) {
      g.put(e, y, rest[0], 'black', 1, 'magenta');
      g.put(e + 1, y, cut(rest.slice(1).join(''), Math.max(0, g.w - e - 2)), '', 1);
    } else g.put(e, y, '█', M);
    const note = top.kind
      ? `tab: ${[...kindsOf(S.org), ...(top.under ? ['subtask'] : [])].join(', ')}, epic`
      : typeof top.note === 'function'
        ? top.note(top.text)
        : top.note;
    if (note && e + rest.length + len(note) + 4 < g.w) g.right(g.w - 1, y, [note, g_]);
    return;
  }
  if (top && top.t === 'edit') {
    const l = vis(top.c, EW);
    g.seq(
      0,
      y,
      [' INSERT ', 'black', 1, 'yellow'],
      '  ',
      [top.id, '', 1],
      [top.pub ? '  comment on GitHub' : top.say ? '  comment' : '  description', g_],
    );
    g.right(g.w - 1, y, [`line ${lineOf(l, top.p) + 1} of ${l.length}`, g_]);
    return;
  }
  if (top && (top.t === 'view' || top.t === 'win')) {
    g.seq(
      0,
      y,
      [' NORMAL ', 'black', 1, 'magenta'],
      '  ',
      [top.name, '', 1],
      [top.t === 'win' ? '  open in a window of its own, q closes it' : '', g_],
    );
    return;
  }
  if (S.sel.length && !top) {
    let room = g.w - 20;
    g.seq(
      0,
      y,
      [' SELECT ', 'black', 1, 'yellow'],
      '  ',
      [`${S.sel.length} selected`, '', 1],
      ...[
        ['v', 'more'],
        ['m', 'move'],
        ['w', 'who'],
        ['p', 'points'],
        ['e', 'epic'],
        ['i', 'priority'],
        ['D', 'due'],
        ['x', 'close'],
        ...(S.tab === 1 || S.tab === 2 ? [['H/L', 'carry']] : []),
        ['q', 'let go'],
      ]
        .filter((q, i, l) => i === l.length - 1 || (room -= len(q[0] + q[1]) + 4) >= 11)
        .flatMap(([k, t]) => ['   ', [k, M, 1], [' ' + t, g_]]),
    );
    return;
  }
  const ref = !x
    ? ''
    : x.t === 'item' || x.t === 'feed' || x.t === 'need'
      ? x.k || ''
      : x.t === 'new'
        ? x.n.id
        : x.t === 'sent'
          ? x.s.id
          : x.t === 'epic'
            ? x.e.n
            : x.t === 'pr'
              ? prName(x.p)
              : x.t === 'bots'
                ? 'updates from bots'
                : x.t === 'vuln'
                  ? x.v.name
                  : x.r.n;
  const pos = n ? `${at(S) + 1}/${n}` : '0/0',
    it = x && x.k && S.d.items[x.k];
  const end = [
      ['● ', S.off ? R : G],
      [
        S.off
          ? 'no connection, trying again'
          : dev && g.w > 100
            ? 'GitHub, 1m ago'
            : S.org.jira
              ? 'Jira, 4s ago'
              : 'live',
        S.off ? R : g_,
      ],
      ...(dev ? [] : ['   ', [pos, g_]]),
      ...(S.sized ? [[`   ${g.w}x${g.h}`, g_]] : []),
    ],
    clock = S.timer ? `${S.timer.k} ${took(ran(S))}` : '';
  let to = g.w - 1 - end.reduce((n, p) => n + len(nm(Array.isArray(p) ? p[0] : p)), 0);
  if (clock && to > 60) {
    to = Math.min(to - 3, g.w - 26);
    g.right(to, y, [I.clock + ' ', G], [clock, '', 1]);
    to -= len(clock) + 2;
  }
  const e = g.seq(0, y, [' NORMAL ', 'black', 1, 'magenta'], '  ', [cut(ref, to - 14), '', 1], '  '),
    left = (...p) => {
      let n = to - 2 - e;
      g.seq(
        e,
        y,
        ...p.map((q) => {
          const [t, ...z] = Array.isArray(q) ? q : [q],
            u = cut(nm(t), n);
          n -= len(u);
          return [u, ...z];
        }),
      );
    };
  if (dev && S.view === 0) {
    const p = x && x.p;
    if (p)
      left([
        (g.w > 100 && p.item ? p.item + ', ' : '') +
          (p.who ? prState(p)[0] : `no reviewer for ${p.age.replace('d', ' days').replace('h', ' hours')}`),
        g_,
      ]);
  } else if (dev) left([pos, g_]);
  else if (it && it.parent && !blocked(S.d, x.k)) left([`subtask of ${it.parent}`, g_]);
  else if (it && blocked(S.d, x.k)) left([I.block + ' ', R], [whyBlocked(S.d, x.k), R]);
  else if (it && brOf(S.d, x.k).some((b) => !b.merged)) {
    const b = brOf(S.d, x.k);
    left([I.branch + ' ', g_], [`${b[0].name} in ${reposOf(S.d, x.k).join(', ')}`, g_]);
  }
  g.right(g.w - 1, y, ...end);
}
function row(g, d, x, y, w, k, right, sel, showPts = true, count = true) {
  const it = d.items[k];
  if (w < 60 && right.reduce((n, p) => n + len(p[0]), 0) > w - 44)
    right = w < 50 ? [] : right.map(([t, ...z]) => [cut(t, Math.floor((w - 40) / right.length)), ...z]);
  if (sel) g.sel(x, y, w);
  const bl = blocked(d, k),
    cm = notes(d, k).length,
    ns = (count && it.subs.length ? ` ${subsDone(d, k)}/${it.subs.length}` : '') + (cm ? `  ${I.msg} ${cm}` : ''),
    tail = showPts ? [[it.parent ? '    ' : num(it.pts).padStart(4), '', 1]] : [],
    room =
      w - 14 - [...right, ...tail].reduce((n, p) => n + len(p[0]), 0) - (bl ? 3 : 1) - lenOf(prioMark(it)) - len(ns),
    due = dueMark(d, k, room > 30);
  g.seq(
    x + 2,
    y,
    MARKED.includes(k) ? [I.boxed, Y] : [I[it.kind], KIND[it.kind]],
    ' ',
    [k, sel ? '' : g_],
    '  ',
    [cut(it.title, room - lenOf(due)), '', sel],
    ...prioMark(it),
    ...due,
    [ns, g_],
    ...(bl ? [' ', [I.block, R]] : []),
  );
  g.right(x + w - 1, y, ...right, ...tail);
}
function lastNote(g, d, x, y, w, id, ep) {
  // the newest comment in one line, and the key that shows them all
  const l = notes(d, id, ep),
    c = l[l.length - 1];
  g.seq(
    x,
    y,
    ['Comments', '', 1],
    ...(c
      ? [
          [`  ${l.length}   `, g_],
          ['c', M, 1],
          [l.length > 1 ? ' shows them' : ' opens it', g_],
        ]
      : [
          ['   ', g_],
          ['c', M, 1],
          [' writes the first one', g_],
        ]),
  );
  if (!c) return y + 2;
  const t = rich(c.text.replace(/\n+/g, ' '), 500)[0]
    .map((q) => q[0])
    .join('');
  g.seq(x, y + 1, [c.who === 'you' ? 'You' : c.who, g_], '  ', cut(t, w - len(c.who) - 2));
  return y + 3;
}
const said = (t, on) =>
  t
    .split(/(@[\w.]*\w)/)
    .filter(Boolean)
    .map((q) => (on(q) ? [q, C, 1] : q));
function talk(g, S, o, low) {
  // all comments on something, oldest first. low: smaller, above the one being written
  const d = S.d,
    l = notes(d, o.id, o.epic);
  if (!l.length) return;
  const h = low ? 17 : 28,
    H = h - (low ? 4 : 7),
    [x, y] = popup(g, 88, h, `Comments on ${o.id}`, low ? '' : 'q back', low ? 1 : 3),
    host = hostOf(d, o.id, o.epic),
    who = names(d, o.id, o.epic)
      .concat('you')
      .map((n) => '@' + n.toLowerCase()),
    lines = [],
    c = l[Math.min(o.i, l.length - 1)];
  l.forEach((q) => {
    const on = q === c,
      ln = (f, top) =>
        lines.push([
          (yy) => {
            if (on) g.sel(x + 1, yy, 86);
            f(yy);
          },
          on && top,
        ]);
    if (lines.length) lines.push([null]);
    ln(
      (yy) =>
        g.seq(
          x + 3,
          yy,
          [q.who === 'you' ? 'You' : q.who, q.who === 'you' ? M : '', 1],
          [`  ${ago(q.t)}${q.edited ? ', edited' : ''}`, g_],
          ...(q.pub
            ? [
                ['   ' + I.github + ' ', Y],
                ['on GitHub', Y],
              ]
            : []),
        ),
      1,
    );
    for (const r of rich(q.text, 80))
      ln((yy) => {
        let z = x + 3;
        for (const [t, u] of r)
          z = u ? g.put(z, yy, t, B, 0, '', u.url) : g.seq(z, yy, ...said(t, (n) => who.includes(n.toLowerCase())));
      });
  });
  if (!o.epic) g.put(x + 3, y + 1, cut(host.title, 80), g_);
  scroll(g, lines, y + 3, H);
  if (low) return;
  g.line(x + 1, y + h - 4, 86);
  const out = d.sent.find((z) => z.id === o.id),
    t = o.epic
      ? ''
      : prNamed(d, o.id)
        ? 'These are on GitHub too, under the pull request.'
        : out || host.via
          ? `Team ${out ? out.team : host.from} sees these too.`
          : '';
  if (t) g.put(x + 3, y + h - 3, t, g_);
  hints(
    g,
    y + h - 2,
    `j/k move, r answer, ${isPub(d, o.id) ? 'c write on GitHub, ' : 'c write, '}${c.who === 'you' ? 'e edit, x delete, ' : ''}${links(c.text).length === 1 && links(c.text)[0].ref ? `enter open ${links(c.text)[0].name}, ` : links(c.text).length ? 'enter open link, ' : ''}u undo`,
    x + 3,
  );
}
function describe(g, x, y, t, w, max, on = -1, more = 'd') {
  // draws a description with link number `on` under the cursor, returns the line after it
  if (!t) {
    g.seq(x, y, ['No description yet. ', g_], ['d', M, 1], [' writes one.', g_]);
    return y + 1;
  }
  const l = rich(t, w);
  if (max < 2 && l.length > 1) {
    g.put(
      x,
      y,
      cut(
        l
          .flat()
          .map((q) => q[0])
          .join(' ')
          .replace(/ +/g, ' '),
        w,
      ),
    );
    return y + 1;
  }
  const n = l.length > max ? max - 1 : l.length,
    off = Math.max(0, Math.min(l.length - n, l.findIndex((q) => q.some((z) => z[1] && z[1].i === on)) - n + 1));
  l.slice(off, off + n).forEach((q, i) => {
    let z = x;
    for (const [s, u] of q)
      z =
        u && u.i === on
          ? g.put(z, y + i, s, 'black', 1, 'magenta', u.url)
          : g.put(z, y + i, s, u ? B : '', 0, '', u ? u.url : '');
  });
  if (n < l.length)
    g.seq(x, y + n, [`${plural(l.length - n, 'more line')}, `, g_], [more, M, 1], [' shows it all', g_]);
  return y + Math.min(l.length, max);
}
function rule(g, x, y, w, label, note = '') {
  const e = g.put(x, y, label + ' ', '', 1),
    n = note ? ' ' + note : '';
  g.seq(e, y, ['╌'.repeat(Math.max(0, x + w - e - len(n))), g_], [n, g_]);
}
// lines: [draw(y), isSelected]; keeps the selected line in view
function scroll(g, lines, y, h, x, w) {
  const s = Math.max(
      0,
      lines.findIndex((l) => l[1]),
    ),
    off = lines.length <= h ? 0 : Math.max(0, Math.min(s - Math.floor(h / 2), lines.length - h));
  lines.slice(off, off + h).forEach((l, i) => l[0] && l[0](y + i));
  return lines.length - off - h;
}
function lanes(g, d, x, y, n, legend) {
  const s = sprint(d),
    fit = [0, 1, 2, 3].reduce((q, i) => q + (s.by[i] ? len(String(s.by[i])) + 11 : 0), 0) <= n,
    a = Math.max(1, Math.floor((n * (d.now.day - 1)) / s.days));
  if (!flowing(d))
    g.seq(x, y, ['━'.repeat(a - 1), M], ' ', [I.run, M, 1], ' ', ['╌'.repeat(Math.max(0, n - a - 4)), g_], ' ', I.flag);
  let p = x,
    lx = x;
  [
    ['done', 3, G, '█'],
    ['in review', 2, Y, '▓'],
    ['in progress', 1, B, '▒'],
    ['to do', 0, g_, '░'],
  ].forEach(([name, i, c, ch], z) => {
    const w = z === 3 ? x + n - p : Math.floor((n * s.by[i]) / Math.max(1, s.total));
    if (w <= 0) return;
    g.put(p, y + 1, ch.repeat(w), c);
    if (legend && (fit || i !== 2)) lx = g.seq(Math.max(p, lx), y + 2, [String(s.by[i]), c, 1], [' ' + name, g_]) + 2;
    p += w;
  });
}
function sprintHead(g, d, y = 2) {
  if (g.wide && d.also && d.also.length)
    g.seq(Math.round(g.w / 2) + 2, y + 1, ['gs', M, 1], [` ${nowName(d.also[0].now)} runs too`, g_]);
  if (flowing(d)) {
    const n = d.prog.length,
      m = d.review.length;
    g.seq(2, y, ['The board keeps running', '', 1], ...(g.wide ? ['  ', ['no sprints', g_]] : []));
    if (g.wide)
      g.right(
        g.R,
        y,
        [String(n), B, 1],
        [' in progress   ', g_],
        [String(m), Y, 1],
        [' in review   ', g_],
        [String(d.done.length), G, 1],
        [' done', g_],
      );
    return;
  }
  if (d.now.idle) {
    g.seq(
      2,
      y,
      ['No sprint is running', '', 1],
      ...(g.wide
        ? [
            '   ',
            ['3', M, 1],
            [' and then ', g_],
            ['s', M, 1],
            [d.plans[0] ? ` to start Sprint ${d.plans[0].no}` : ' to plan and start one', g_],
          ]
        : []),
    );
    return;
  }
  const s = sprint(d),
    n = nowName(d.now),
    at = `  day ${d.now.day} of ${s.days}`;
  if (g.wide) {
    g.seq(2, y, [n, '', 1], '  ', [cut(d.now.goal || 'no goal yet', g.w - 64), d.now.goal ? '' : g_]);
    g.right(g.R, y, paceText(s.behind), [
      `${at}, ends ${((e) => (e === d.today ? 'today' : e - d.today < 7 * DAY ? WD[new Date(e).getUTCDay()] : dstr(e)))(endOf(d, 0))}`,
      g_,
    ]);
  } else {
    g.seq(1, y, [n, '', 1], [at, g_]);
    g.right(g.w - 1, y, paceText(s.behind));
  }
}

function two(g, side, min, part, gap = 1) {
  // [left, right, width of the left one, where the right one starts, its width]. A panel that isn't shown is drawn on nothing
  const off = () => {
    const q = new Grid(g.w, g.h);
    q.off = true;
    return q;
  };
  const b = Object.create(g);
  if (!g.wide) return side ? [off(), b, g.w, 0, g.w] : [g, off(), g.w, 0, g.w];
  const w = Math.max(min, Math.min(Math.round(g.w * part), min + 28));
  return [g, b, g.w - w - gap, g.w - w, w];
}
const below = (g, y, ...p) => {
  let n = g.w - 4;
  g.seq(
    2,
    y,
    ...p.map((q) => {
      const [t, ...z] = Array.isArray(q) ? q : [q],
        u = cut(nm(t), n);
      n -= len(u);
      return [u, ...z];
    }),
  );
}; // one line under a panel, cut at the edge

// ---- 1 Home -----------------------------------------------------------------------------------
function homeRight(d, k, small) {
  if (blocked(d, k)) return [['blocked', R]];
  const p = firstPr(d, k)[0];
  if (p) {
    const [t, c] = prState(p);
    return [
      [`${I.pr} #${p.n} `, ''],
      [t, c],
    ];
  }
  return brOf(d, k).length ? [...(small ? [] : [[I.branch + ' ', g_]]), ['branch only', g_]] : [];
}
function sub(g, d, x, y, w, k, tree, sel) {
  // a subtask under its item: who has it and its status
  const it = d.items[k],
    done = it.st === 'done';
  if (sel) g.sel(x, y, w);
  g.seq(
    x + 4,
    y,
    [tree, g_],
    MARKED.includes(k) ? [I.boxed, Y] : [I.sub, done ? G : M],
    ' ',
    [k, g_],
    '  ',
    [
      cut(it.title, w - 37 - (blocked(d, k) ? 2 : 0) - (done ? 0 : lenOf([...prioMark(it), ...dueMark(d, k)]))),
      done ? g_ : '',
      sel,
    ],
    ...(done ? [] : [...prioMark(it), ...dueMark(d, k)]),
    ...(blocked(d, k) ? [' ', [I.block, R]] : []),
  );
  g.put(x + w - 20, y, cut(it.who || 'nobody', 7), g_);
  g.right(x + w - 1, y, place(d, spot(d, k)));
}
function home(g, S) {
  const d = S.d,
    [a, b, LW, X, RW] = two(g, S.pane[0], 48, 0.4),
    slim = !g.wide || g.low > 4,
    top = slim ? 6 : 8,
    end = g.wide ? g.B : g.B - 2,
    more = end - top > 15,
    f = S.pane[0],
    side = f === 1 && !g.wide ? [b, a] : f === 2 && !g.wide ? [a, b] : [b, b],
    l = listOf(S, 0).map((x) => x.k),
    cur = at(S, 0),
    sel = l[cur],
    own = l.filter((k) => d.items[k].who === 'you' && !(d.items[k].parent && l.includes(d.items[k].parent)));
  sprintHead(g, d);
  if (d.now.idle) {
    const p = d.past[d.past.length - 1];
    g.seq(
      2,
      4,
      p
        ? [`Sprint ${p.no} was completed with ${p.done} of ${p.total} points done.`, g_]
        : ['A new team. a adds work. s on Backlog plans a sprint, or turn sprints off in the settings with ,', g_],
    );
  } else {
    if (!flowing(d)) {
      g.put(2, slim ? 3 : 4, 'Time', g_);
      g.right(g.R, slim ? 3 : 4, [plural(sprint(d).days - d.now.day, 'day'), g_]);
    }
    g.put(2, slim ? 4 : 5, 'Work', g_);
    lanes(g, d, 8, slim ? 3 : 4, g.w - 20, !slim);
    g.right(g.R, slim ? 4 : 5, [`${sprint(d).total} pts`, g_]);
  }
  a.box(
    0,
    top,
    LW,
    end - top + 1,
    'My work',
    notWho(S) ? filterText(notWho(S)) : `${plural(own.length, 'item')}, ${pts(d, own)} pts`,
    f === 0,
  );
  const lines = [];
  let n = 0;
  for (const { name, c, rows } of mine(S)) {
    if (!rows.length) continue;
    if (lines.length) lines.push([null]);
    lines.push([(y) => a.put(3, y, name, c, 1)]);
    for (const { k, tree } of rows) {
      const on = n++ === cur;
      lines.push([
        (y) =>
          tree
            ? sub(a, d, 1, y, LW - 2, k, tree, f === 0 && on)
            : row(
                a,
                d,
                1,
                y,
                LW - 2,
                k,
                d.items[k].parent ? [[`in ${d.items[k].parent}`, g_]] : homeRight(d, k, LW < 71),
                f === 0 && on,
                true,
                false,
              ),
        on,
      ]);
    }
  }
  if (!l.length)
    a.put(
      3,
      top + 2,
      d.now.idle
        ? 'Your work shows up here when a sprint starts.'
        : notWho(S)
          ? 'None of your work matches the filter. q shows everything.'
          : 'Nothing left with your name on it. a adds something.',
      g_,
    );
  scroll(a, lines, slim ? top + 1 : top + 2, end - top - (slim ? 1 : 2) - (more ? 5 : 0) + (more && !slim ? 0 : 0));
  const e = sel && d.epics.find((q) => q.n === epicOf(d, sel));
  if (e && more) {
    const s = epic(d, e),
      N = Math.min(40, LW - 31),
      w = Math.round((N * s.done) / s.total);
    a.line(1, end - 4, LW - 2);
    a.seq(3, end - 3, [I.epic + ' ', M], [e.n, '', 1], [`   epic of ${sel}`, g_]);
    a.seq(3, end - 2, ['█'.repeat(w), G], ['░'.repeat(N - w), g_], [`  ${s.done} of ${s.total} items done`, g_]);
  }
  const ns = needsOf(d),
    els = elsewhere(S),
    [nb, vb] = side,
    NH = g.wide ? Math.round((end - top + 1) * 0.52) : end - top + 1,
    VY = g.wide ? top + NH : top,
    VH = end - VY + 1,
    seen = VH - 4;
  nb.box(X, top, RW, NH, 'Needs you', String(ns.length), f === 1);
  const ow = els ? 1 : 0,
    gap = ns.length > 3 || NH < 12 ? 2 : 3,
    fit = gap < 3 ? Math.floor((NH - 2 - ow) / 2) : 3,
    nf = f === 1 ? Math.max(0, at(S, 1) - fit + 1) : 0;
  if (ns.length > nf + fit) nb.right(X + RW - 2, top + NH - 1, [` ${ns.length - nf - fit} more `, g_]);
  ns.slice(nf, nf + fit).forEach((n, i) => {
    const y = top + gap - 1 + gap * i;
    if (f === 1 && i + nf === at(S, 1)) {
      nb.sel(X + 1, y, RW - 2);
      nb.sel(X + 1, y + 1, RW - 2);
    }
    nb.seq(X + 2, y, [I[n.ic], n.c], '  ', cut(n.a, RW - 12));
    nb.right(X + RW - 2, y, [n.t, g_]);
    nb.put(X + 5, y + 1, cut(n.b, RW - 7), g_);
  });
  if (!ns.length) nb.put(X + 2, top + 2, 'Nobody is waiting for you.', g_);
  if (els) nb.seq(X + 2, top + NH - 2, ['S', M, 1], '  ', [cut(els, RW - 7), Y]);
  vb.box(X, VY, RW, VH, 'Live', '', f === 2);
  const ff = f === 2 ? Math.max(0, at(S, 2) - seen + 1) : 0;
  if (d.feed.length > ff + seen) vb.right(X + RW - 2, end, [` ${d.feed.length - ff - seen} earlier `, g_]);
  d.feed.slice(ff, ff + seen).forEach(([t, ic, c, who, what], i) => {
    if (f === 2 && i + ff === at(S, 2)) vb.sel(X + 1, VY + 2 + i, RW - 2);
    vb.seq(X + 2, VY + 2 + i, [t, g_], '  ', [I[ic], c], '  ', [who, '', 1], cut(what, RW - 15 - len(who)));
  });
  if (!g.wide) {
    if (f)
      below(
        g,
        g.B - 1,
        ['h', M, 1],
        [f === 1 ? ' my work' : ' needs you', g_],
        ...(f === 1 ? ['   ', ['l', M, 1], [' what just happened', g_]] : []),
      );
    else
      below(
        g,
        g.B - 1,
        ['l', M, 1],
        '  ',
        [I.bell + ' ', Y],
        [ns.length ? `${ns.length} ${ns.length === 1 ? 'needs' : 'need'} you` : 'nobody waits for you', '', 1],
        ...(els ? ['   ', ['S', M, 1], '  ', [els, Y]] : []),
        [ns.length ? `   ${ns[0].a}` : '', g_],
      );
  }
  hints(
    g,
    g.h - 3,
    f === 0
      ? 'j/k move, h/l panel, enter open, m move, b branch, a add, c comments, v select, / find, ? all keys'
      : 'j/k move, h/l panel, enter open, x clear, / find, : command, ? all keys',
  );
}

// ---- 2 Board ----------------------------------------------------------------------------------
const short = (l, n, w) => (l.length > n ? [...l.slice(0, n - 1), cut(l.slice(n - 1).join(' '), w)] : l);
function cardLines(S, k, w, { sel, done, small, countSubtasks }) {
  // the card as lines: [left parts, right parts]
  const d = S.d,
    it = d.items[k],
    p = firstPr(d, k),
    bs = brOf(d, k),
    bare = openBr(d, k),
    pt = [num(it.pts), done && !sel ? g_ : '', done && !sel ? 0 : 1],
    bl = blocked(d, k),
    by = bl && blockedBy(d, k);
  const mark = MARKED.includes(k) && [I.boxed, Y];
  const count = countSubtasks
    ? [
        [
          [
            [I.boxed + ' ', G],
            [`${subsDone(d, k)} of ${it.subs.length}${small ? ' done' : ' subtasks'}`, g_],
          ],
          [],
        ],
      ]
    : [];
  if (done && !sel) return [[[mark || [I.ok, G], ' ', [k, g_]], [pt]], [[[cut(it.title, w), g_]], []], ...count];
  const o = [
      [
        [
          mark || [I[done ? 'ok' : it.kind], done ? G : KIND[it.kind]],
          ' ',
          [k, sel ? '' : g_],
          ...(bl
            ? ['  ', [I.block + (small ? '' : ' blocked'), R]]
            : notes(d, k).length
              ? [[`  ${I.msg} ${notes(d, k).length}`, g_]]
              : []),
          ...(isMid(d, k) ? [' ', [I.plus, C]] : []),
          ...prioMark(it),
        ],
        [pt],
      ],
      ...short(wrap(it.title, w), small && !sel ? 2 : 9, w).map((t) => [[[t, '', sel]], []]),
    ],
    who = [it.who || 'nobody yet', g_];
  if (sel && !done && (p.length || bare.length)) {
    o.push([[], []]);
    for (const q of p.slice(0, 5)) {
      const [t, c] = prState(q);
      o.push([[...(small ? [] : [[cut(q.repo, 7).padEnd(7), g_]]), `#${q.n} `, [t, c]], []]);
    }
    for (const b of bare.slice(0, 3))
      o.push([
        [
          [I.branch + ' ', g_],
          ...(small
            ? [[b.repo, g_]]
            : [
                [cut(b.repo, w - 14).padEnd(7), g_],
                [' branch only', g_],
              ]),
        ],
        [],
      ]);
    if (bare.length > 3) o.push([[[`and ${bare.length - 3} more`, g_]], []]);
  }
  o.push(...count);
  if (bl && !by) {
    const t = wrap(it.stuck, w),
      n = sel ? 4 : 2;
    t.slice(0, n).forEach((l, i) =>
      o.push([[[i === n - 1 && t.length > n ? cut(l + ' …………', Math.min(w, len(l) + 1)) : l, R]], []]),
    );
  }
  if (it.due && !done) o.push([[[`${I.cal} due ${dueWord(d, it)}`, dueColor(d, it)]], []]);
  let right = [];
  if (by) right = [[`by ${by}${allWaits(d, k).length > 1 ? ` +${allWaits(d, k).length - 1}` : ''}`, R]];
  else if (sel && (p.length || bare.length)) right = [];
  else if (p.length > 1) {
    const a = p.filter((q) => q.group === 'ready').length;
    right = [
      [I[a === p.length ? 'ok' : 'eye'] + ' ', a === p.length ? G : Y],
      [`${p.length} PRs, ${a} approved`, g_],
    ];
  } else if (p.length) {
    const [, c, ic] = prState(p[0]);
    right = [
      [I[ic] + ' ', c],
      [cut(prName(p[0]), w - 4 - len(it.who || 'nobody yet')), g_],
    ];
  } else if (bs.length)
    right = [
      [I.branch + ' ', g_],
      [bs.length > 1 ? `${bs.length} repos` : cut(bs[0].repo, w - 4 - len(it.who || 'nobody yet')), g_],
    ];
  else right = [];
  o.push([[who], right]);
  return o;
}
const SUBTASKS_WITHOUT_CURSOR = 4;
function subLines(S, k, w, sel) {
  const d = S.d,
    small = w < 24,
    it = d.items[k],
    status = spot(d, k),
    [, name, c] = colsOf(d).find(([l]) => l === status),
    done = status === 'done',
    bl = blocked(d, k),
    by = bl && blockedBy(d, k),
    soon = it.due && !done && dueIn(d, it) <= 1,
    tag = [...(soon ? [[I.cal + ' ', dueColor(d, it)]] : []), [cut(name, Math.max(11, Math.floor(w * 0.4))), c || g_]],
    room = w - 3 - (small ? 0 : tag.reduce((n, q) => n + len(q[0]), 0)),
    mark = MARKED.includes(k) ? [I.boxed, Y] : bl ? [I.block, R] : done ? [I.ok, G] : [I.sub, small && c ? c : M],
    head = (t, right) => [[mark, ' ', [t, done && !sel ? g_ : '', sel]], right];
  if (!sel) return [head(cut(it.title, room), small ? [] : tag)];
  const p = firstPr(d, k),
    title = it.title.trim().replace(/\s+/g, ' '),
    first = wrap(title, room)[0],
    rest = title.slice(first.length).trim();
  return [
    head(first, small ? [] : tag),
    ...wrap(rest, w - 2).map((t) => [['  ', [t, '', 1]], []]),
    ...(small ? [[['  ', ...tag], []]] : []),
    [['  ', [`${k}  ${it.who || 'nobody yet'}`, g_]], p.length && !small ? [[prName(p[0]), prState(p[0])[1]]] : []],
    ...(it.due && !done ? [[['  ', [`${I.cal} due ${dueWord(d, it)}`, dueColor(d, it)]], []]] : []),
    ...(bl ? [[['  ', [cut(by ? `by ${by}` : it.stuck, w - 2), R]], []]] : []),
  ];
}
function wholeCard(S, { k, subs }, w, cursor, done, small) {
  const d = S.d,
    inside = cursor === k || subs.includes(cursor),
    open = subs.filter((q) => spot(d, q) !== 'done'),
    openFirst = [...open, ...subs.filter((q) => !open.includes(q))].slice(0, SUBTASKS_WITHOUT_CURSOR),
    shown = inside ? subs : small ? [] : subs.filter((q) => openFirst.includes(q)),
    all = d.items[k].subs.filter((q) => !done || spot(d, q) !== 'done'),
    more = shown.length ? all.length - shown.length : 0,
    lines = cardLines(S, k, w, {
      sel: cursor === k || (inside && !small),
      done,
      small,
      countSubtasks: !shown.length && all.length > 0,
    }),
    starts = [];
  let from = 0,
    to = lines.length;
  for (const q of shown) {
    const l = subLines(S, q, w, q === cursor);
    starts.push(lines.length);
    if (q === cursor) [from, to] = [lines.length, lines.length + l.length];
    lines.push(...l);
  }
  if (more) lines.push([['  ', [`${plural(more, 'more subtask')}`, g_]], []]);
  return { lines, from, to, inside, starts, more };
}
function fitCard({ lines, from, to, inside, starts, more }, rows, small) {
  if (lines.length <= rows) return { lines, from, to: inside ? to : 0 };
  const skip = inside ? Math.min(from, Math.max(0, to - rows + 1)) : 0,
    below = starts.filter((n) => n >= skip + rows - 1).length + more,
    cutOff = lines.length - skip > rows && below > 0,
    mark = [['  ', [small ? `${below} more` : plural(below, 'more subtask'), g_]], []];
  return {
    lines: cutOff ? [...lines.slice(skip, skip + rows - 1), mark] : lines.slice(skip, skip + rows),
    from: from - skip,
    to: inside ? to - skip : 0,
  };
}
function board(g, S) {
  const d = S.d;
  sprintHead(g, d);
  g.seq(
    2,
    3,
    [I.filter + ' ', S.filter ? Y : g_],
    [cut(filterText(S.filter), g.w - 34 - (d.now.idle || !midIn(d).length ? 0 : g.wide ? 27 : 13)), S.filter ? Y : g_],
    '   ',
    ['f', M, 1],
    [S.filter ? ' changes it' : ' filters', g_],
  );
  let x = 0;
  const nb = ['todo', 'prog', 'review', 'done']
      .flatMap((l) => d[l])
      .flatMap((k) => [k, ...d.items[k].subs])
      .filter((k) => blocked(d, k)).length,
    mid = midIn(d).length,
    tell = [
      ...(mid
        ? [
            [I.plus + ' ', C],
            [`${mid} added${g.wide ? ' since the start' : ''}`, g_],
          ]
        : []),
      ...(mid && nb ? ['   '] : []),
      ...(nb
        ? [
            [I.block + ' ', R],
            [`${nb} blocked`, R],
          ]
        : []),
    ];
  if (tell.length) g.right(g.R, 3, ...tell);
  const all = colsOf(d),
    N = Math.min(
      all.length,
      g.wide ? Math.max(4, Math.floor((g.w + 1) / 30)) : Math.min(4, Math.floor((g.w + 1) / 20)),
    ),
    CW = Math.floor((g.w - N + 1) / N),
    wider = g.w - N + 1 - CW * N,
    bot = g.B - 1,
    y0 = g.low > 4 ? 6 : 7,
    small = CW < 24,
    clip = (l, n) =>
      l.map((q) => {
        const [t, ...z] = Array.isArray(q) ? q : [q],
          u = cut(nm(t), n);
        n -= len(u);
        return [u, ...z];
      }),
    left = Math.max(0, Math.min(S.pane[1] - Math.max(0, N - 2), all.length - N)),
    names_ = (a) => cut(a.map((q) => q[1]).join(', '), Math.floor(g.w / 2) - 5);
  if (left) g.seq(2, 4, ['« ', M, 1], [names_(all.slice(0, left)), g_]);
  if (left + N < all.length) g.right(g.R, 4, [names_(all.slice(left + N)), g_], [' »', M, 1]); // the rest is to the side, h and l scroll there
  all.forEach(([l, name, c], i) => {
    if (i < left || i >= left + N) return;
    const f = S.pane[1] === i,
      w = CW + (f ? wider : 0),
      col = column(S, i),
      ks = col.map((z) => z.k),
      cursor = f ? (listOf(S, i)[at(S, i)] || {}).k : '',
      s = Math.max(
        0,
        col.findIndex((z) => z.k === cursor || z.subs.includes(cursor)),
      );
    const cap = d.now.idle ? 0 : capOf(d, l),
      n = inCol(d, l);
    g.box(x, 5, w, bot - 4, name, cap ? '' : small ? String(ks.length) : `${ks.length}, ${pts(d, ks)} pts`, f, c);
    if (cap) g.right(x + w - 2, 5, [small ? ` ${n}/${cap} ` : ` ${n} of ${cap} `, n > cap ? R : g_, n > cap]);
    const cards = col.map((z) => wholeCard(S, z, w - 5, cursor, l === 'done', small));
    let from = 0;
    const tall = (a, b) => cards.slice(a, b + 1).reduce((n, q) => n + q.lines.length + 1, 0);
    while (f && from < s && tall(from, s) > bot - y0 + 1) from++;
    let y = y0,
      j = from;
    for (; j < cards.length && (y + cards[j].lines.length <= bot || j === from || (f && j === s)); j++) {
      const card = fitCard(cards[j], bot - y, small);
      card.lines.forEach(([a, b], n) => {
        if (y >= bot) return;
        const all_ = (q) => q.reduce((n, p) => n + len(nm(Array.isArray(p) ? p[0] : p)), 0);
        if (b.length && all_(a) + all_(b) + 1 > w - 5)
          b =
            small && b.length > 1 && len(b[0][0]) < 3 && all_(a) + 3 <= w - 5
              ? [[b[0][0].trim(), b[0][1]]]
              : clip(b, Math.max(0, w - 6 - all_(a)));
        a = clip(a, w - 5);
        if (n >= card.from && n < card.to) g.sel(x + 1, y, w - 2);
        g.seq(x + 3, y, ...a);
        if (b.length) g.right(x + w - 2, y, ...b);
        y++;
      });
      y++;
    }
    if (from) g.put(x + 3, y0 > 6 ? 6 : bot, `${from} above`, g_);
    if (j < cards.length)
      g.right(x + w - 2, bot, [small && from ? ` +${cards.length - j} ` : ` ${cards.length - j} more `, g_]);
    if (!ks.length) g.put(x + 3, y0, 'empty', g_);
    x += w + 1;
  });
  hints(
    g,
    g.h - 3,
    'j/k card, h/l column, H/L move it, enter open, a add, c comments, B link, v select, / find, ? all keys',
  );
}

// ---- 3 Backlog --------------------------------------------------------------------------------
function room(g, d, x, y, w, i = 1) {
  const q = seq(d, i),
    plan = q.p ? pts(d, d[q.p.id]) : 0,
    carry = i === 1 ? sprint(d).carry : 0,
    n = Math.max(cap(d, q.weeks), plan + carry, 1),
    a = Math.round((w * plan) / n),
    b = Math.round((w * carry) / n);
  g.seq(x, y, ['█'.repeat(a), B], ['▒'.repeat(b), Y], ['░'.repeat(Math.max(0, w - a - b)), g_]);
}
function backlogLines(g, S, w, f) {
  const d = S.d,
    c = cuts(d),
    shown = listOf(S, 0).map((x) => x.k),
    sel = shown[at(S, 0)],
    lines = [];
  const add = (ks, label, note) => {
    ks = ks.filter((k) => shown.includes(k));
    if (!ks.length) return;
    if (lines.length) lines.push([null]);
    lines.push([(y) => rule(g, 3, y, w - 3, label, note)]);
    for (const k of ks) {
      const it = d.items[k];
      lines.push([
        (y) =>
          row(
            g,
            d,
            1,
            y,
            w,
            k,
            [it.pts == null && it.from ? [`new, from ${it.from}`, Y] : [cut(it.epic, 18), g_]],
            f && k === sel,
          ),
        k === sel,
      ]);
    }
  };
  if (flowing(d)) add(d.backlog, 'Next up', 'the top goes first');
  else
    c.sprints.forEach((s, i) =>
      add(s.ks, `Fits in Sprint ${s.no}`, `${pts(d, s.ks)} pts${i && i === c.sprints.length - 1 ? ' so far' : ''}`),
    );
  if (!flowing(d)) add(c.bare, 'Needs points');
  if (!lines.length)
    lines.push(
      [null],
      [
        (y) =>
          g.put(
            3,
            y,
            S.filter && d.backlog.length
              ? 'Nothing matches the filter. q shows everything.'
              : 'The backlog is empty. a adds the first item.',
            g_,
          ),
      ],
    );
  return lines;
}
function backlogFlow(g, S) {
  // without sprints: the backlog, and the To do column it feeds
  const d = S.d,
    f = S.pane[2],
    [a, b, LW, X, RW] = two(g, f, 48, 0.4),
    H = g.B - 4,
    l = listOf(S, 1).map((x) => x.k),
    cur = here({ ...S, ov: [] });
  g.seq(2, 2, ['The board keeps running', '', 1], '  ', ['take work from the top when there is room', g_]);
  if (S.filter) g.seq(2, 3, [I.filter + ' ', Y], [filterText(S.filter), Y]);
  a.box(0, 4, LW, H, 'Backlog', `${plural(d.backlog.length, 'item')}, ${pts(d, d.backlog)} pts`, !f);
  scroll(a, backlogLines(a, S, LW - 2, !f), 5, H - 2);
  b.box(X, 4, RW, H, 'To do, on the board', `${plural(d.todo.length, 'item')}, ${pts(d, d.todo)} pts`, f > 0);
  const lines = l.map((k, j) => {
    const on = f && j === at(S, 1);
    return [(y) => row(b, d, X + 1, y, RW - 2, k, [], on), on];
  });
  if (!l.length) b.put(X + 2, 6, d.todo.length ? 'Nothing matches the filter.' : 'Empty. L brings an item here.', g_);
  scroll(b, lines, 6, H - 7);
  if (cur && cur.k) {
    b.line(X + 1, g.B - 4, RW - 2);
    b.seq(
      X + 2,
      g.B - 3,
      [f ? 'H' : 'L', M, 1],
      [f ? ' sends ' : ' puts ', g_],
      [cur.k, '', 1],
      [f ? ' back to the backlog' : ' on the board', g_],
    );
  }
  if (!g.wide)
    below(
      g,
      g.B,
      [f ? 'h' : 'l', M, 1],
      [f ? ' the backlog' : ` To do, on the board, ${plural(d.todo.length, 'item')}`, g_],
    );
  hints(
    g,
    g.h - 3,
    'j/k move, J/K reorder, H/L carry, h/l panel, p points, w who, a add, v select, / find, ? all keys',
  );
}
function backlog(g, S) {
  if (flowing(S.d)) return backlogFlow(g, S);
  const d = S.d,
    f = S.pane[2],
    [a, b, LW, X, RW] = two(g, f, 48, 0.4),
    H = g.B - 4,
    low = g.low > 4,
    E = X + RW - 2,
    i = f || look(S),
    p = d.plans[i - 1],
    q = seq(d, i),
    inIt = p ? d[p.id] : [],
    plan = pts(d, inIt),
    carry = i === 1 ? sprint(d).carry : 0,
    free = freeIn(d, i),
    nx = p ? listOf(S, i).map((x) => x.k) : [],
    cur = here({ ...S, ov: [] });
  if (p) {
    g.seq(2, 2, [`Planning Sprint ${p.no}`, '', 1], '  ', [
      `${span(q)}, ${lenText(q.days)}${q.start === d.today ? ', starts today' : `, from a ${WD[new Date(q.start).getUTCDay()]}`}`.slice(
        0,
        g.wide ? 99 : len(span(q)),
      ),
      g_,
    ]);
    g.right(g.R, 2, freeText(free), [
      !g.wide ? '' : `  usual pace is ${cap(d, q.weeks)}${q.days === 10 ? ' a sprint' : ` in ${lenText(q.days)}`}`,
      g_,
    ]);
  } else g.seq(2, 2, ['No sprint is planned', '', 1], '  ', [`${planKeys(d)} plans one`, g_]);
  if (S.filter) g.seq(2, 3, [I.filter + ' ', Y], [filterText(S.filter), Y]);
  else if (d.now.idle && p)
    g.seq(
      2,
      3,
      ['No sprint is running. ', Y],
      ['s', M, 1],
      [' and then ', g_],
      ['s', M, 1],
      [` starts Sprint ${d.plans[0].no}`, g_],
    );
  if (d.plans.length && (g.wide || (!S.filter && !d.now.idle))) {
    const from = Math.max(0, Math.min(i - 3, d.plans.length - 5));
    let x = X + 2;
    if (from) x = g.put(x, 3, '… ', g_);
    d.plans.slice(from, from + 5).forEach((z, n) => {
      const on = from + n === i - 1;
      x = g.put(x, 3, n || from ? ` ${z.no} ` : ` Sprint ${z.no} `, on ? '' : g_, on, on ? 'black' : '') + 1;
    });
    if (d.plans.length > from + 5) g.put(x, 3, '…', g_);
    g.right(g.R, 3, ['s', M, 1], [' all sprints', g_]);
  }
  a.box(0, 4, LW, H, 'Backlog', `${plural(d.backlog.length, 'item')}, ${pts(d, d.backlog)} pts`, f === 0);
  const more = scroll(a, backlogLines(a, S, LW - 2, f === 0), 5, H - 2);
  if (more > 0) a.right(LW - 2, g.B - 1, [` ${more} more lines `, g_]);
  b.box(
    X,
    4,
    RW,
    H,
    p ? `Sprint ${p.no}` : 'Next sprint',
    p ? `${plural(inIt.length, 'item')}, ${plan} pts` : '',
    f > 0,
  );
  if (!p) {
    b.seq(
      X + 2,
      6,
      ['s', M, 1],
      ...(sprintRows(d).length
        ? [
            [' and then ', g_],
            ['a', M, 1],
          ]
        : []),
      [' plans the next sprint.', g_],
    );
    return hints(
      g,
      g.h - 3,
      'j/k move, J/K reorder, s sprints, p points, w who, a add, A subtask, f filter, / find, ? all keys',
    );
  }
  b.put(X + 2, 5, cut(p.goal || 'no goal yet', RW - 4), p.goal ? '' : g_);
  room(b, d, X + 2, 6, RW - 4, i);
  b.seq(
    X + 2,
    7,
    [String(plan), B, 1],
    [' planned   ', g_],
    ...(carry
      ? [
          [String(carry), Y, 1],
          [' may carry over   ', g_],
        ]
      : []),
    ...(free < 0
      ? [
          [String(-free), R, 1],
          [' too many', g_],
        ]
      : [
          [String(free), '', 1],
          [' free', g_],
        ]),
  );
  const lines = nx.map((k, n) => [(y) => row(b, d, X + 1, y, RW - 2, k, [], f > 0 && n === at(S, i)), n === at(S, i)]);
  if (!lines.length) b.put(X + 2, 9, 'Empty. L brings items in from the backlog.', g_);
  const who = {};
  if (!low)
    for (const k of inIt) {
      const w = d.items[k].who || 'nobody';
      who[w] = (who[w] || 0) + (d.items[k].pts || 0);
    }
  const names = Object.entries(who).sort((a, b) => b[1] - a[1]),
    idle = low ? [] : tm(d).people.filter((p) => !who[p] && who[p] !== 0);
  const wy = g.B - 3 - names.length - (idle.length ? 1 : 0) - 1,
    y0 = low ? g.B - 3 : Math.max(16 - g.low, Math.min(9 + lines.length + 1, wy - 5));
  const rest = scroll(b, lines, 9, y0 - 9);
  if (cur && cur.k) {
    const p = d.items[cur.k].pts;
    b.line(X + 1, y0, RW - 2);
    if (rest > 0) b.right(E, y0, [` ${rest} more `, g_]);
    if (f === 0)
      b.seq(
        X + 2,
        y0 + 1,
        ['L', M, 1],
        [' adds ', g_],
        [cur.k, '', 1],
        ...(p == null
          ? [[', it needs points first', g_]]
          : free - p < 0
            ? [
                [' and goes ', g_],
                [`${plural(p - free, 'point')} over`, R],
              ]
            : [[` and leaves ${plural(free - p, 'point')} free`, g_]]),
      );
    else
      b.seq(
        X + 2,
        y0 + 1,
        ['H', M, 1],
        [' sends ', g_],
        [cur.k, '', 1],
        [i > 1 ? ` back to ${d.plans[i - 2].no}` : ' to the backlog', g_],
        ...(d.plans[i]
          ? [
              ['   L', M, 1],
              [` to ${d.plans[i].no}`, g_],
            ]
          : []),
      );
    if (!low) b.line(X + 1, y0 + 2, RW - 2);
  }
  const base = Math.min(g.wide ? Math.max(20, y0 + 4) : y0 + 4, wy);
  if (!low) b.put(X + 2, base, 'Who has what', '', 1);
  names.forEach(([n, p], i) => {
    b.seq(X + 2, base + 1 + i, [n.padEnd(8), n === 'you' ? '' : g_], ['━'.repeat(Math.min(33, p * 3)), B]);
    b.right(E, base + 1 + i, [String(p), '', 1]);
  });
  if (idle.length) b.seq(X + 2, base + 1 + names.length, [idle.join(', ').padEnd(7) + ' ', g_], ['nothing yet', g_]);
  const code = [...new Set(inIt.flatMap((k) => reposOf(d, k)))];
  if (code.length && !low) b.put(X + 2, g.B - 2, cut(`branches in ${code.join(', ')}`, RW - 4), g_);
  if (!g.wide)
    below(
      g,
      g.B,
      ...(f
        ? [
            ['h', M, 1],
            [i > 1 ? ` Sprint ${d.plans[i - 2].no}` : ' the backlog', g_],
            ...(d.plans[i] ? ['   ', ['l', M, 1], [` Sprint ${d.plans[i].no}`, g_]] : []),
          ]
        : [
            ['l', M, 1],
            [` Sprint ${p.no}, ${plan} pts planned`, g_],
            ...(cur && cur.k ? ['   ', ['L', M, 1], [` puts ${cur.k} in it`, g_]] : []),
          ]),
    );
  hints(
    g,
    g.h - 3,
    f === 0
      ? 'j/k move, J/K reorder, L into sprint, l to sprint, s sprints, p points, a add, v select, / find, ? all keys'
      : 'j/k move, J/K reorder, H/L carry, h/l sprint, s manage them, p points, v select, a add, / find, ? all keys',
  );
}

// ---- 4 Epics ----------------------------------------------------------------------------------
function strip(g, d, x, y0, step, w, list) {
  const dpc = 118 / w; // the whole period always fits
  const c = (t) => Math.max(x, Math.min(x + w, x + Math.floor((t - D0) / DAY / dpc)));
  let far = 0;
  for (const m of [11, 12, 1, 2]) {
    const q = c(day(m, 1));
    if (q >= far) far = g.put(q, y0, MON[m - 1], g_) + 2;
  }
  const t = c(d.today);
  g.put(t, y0, I.run, M, 1);
  for (let j = 1; j <= list.length * step; j++) g.put(t, y0 + j, '┊', M);
  list.forEach((e, i) => {
    const s = epic(d, e),
      y = y0 + 1 + i * step;
    if (s.empty) {
      if (e.goal) g.put(c(e.goal), y, I.flag);
      return;
    }
    const a = c(e.start),
      b = c(s.end),
      f = c(e.goal || s.end),
      k = a + Math.round(((b - a) * s.done) / s.total);
    for (let q = a; q < b; q++) g.put(q, y, step === 1 ? '▄' : q < k ? '█' : '░', q < k ? G : g_);
    if (s.over > 0) {
      for (let q = f + 2; q <= b; q++) g.put(q, y, step === 1 ? '▄' : '▒', R);
      g.put(f - 1, y, ` ${I.flag} `);
    } else if (e.goal) g.put(Math.max(f, b + 1), y, I.flag);
  });
}
const lateText = (s, e) =>
  s.empty
    ? ['no items yet', g_]
    : e && !e.goal && s.left.length
      ? ['no date', g_]
      : s.over > 0
        ? [`${plural(s.weeks, 'week')} late`, R, 1]
        : !s.left.length
          ? ['done', G, 1]
          : ['on track', G, 0];
function epics(g, S) {
  if (!S.d.epics.length) {
    g.box(0, 4, g.w, g.B - 4, 'Epics', '', true);
    g.put(3, 7, 'No epics yet. An epic is a bigger goal that several stories work towards.');
    g.seq(3, 9, ['a', M, 1], [' adds the first one, with a date if you have one.', g_]);
    return hints(g, g.h - 3, 'a new epic, / find, : command, ? all keys');
  }
  const d = S.d,
    f = S.pane[3],
    i = at(S, 0),
    e = d.epics[i],
    s = epic(d, e),
    late = d.epics.filter((q) => epic(d, q).over > 0).length;
  const rest = g.B - 4,
    TH =
      rest >= 26
        ? Math.min(15 + Math.floor((rest - 26) / 2), Math.max(15, d.epics.length * 2 + 3))
        : Math.max(6, Math.min(Math.round(rest * 0.58), d.epics.length + 3)),
    rows = TH - 3,
    step = d.epics.length * 2 > rows ? 1 : 2,
    fit = Math.floor(rows / step),
    from = Math.max(0, Math.min(i - (fit >> 1), d.epics.length - fit)),
    list = d.epics.slice(from, from + fit),
    YB = 4 + TH,
    BH = rest - TH,
    [, b, LW, X, RW] = two(g, 0, 48, 0.4),
    sx = g.wide ? 36 : 35,
    sw = g.wide ? g.w - 61 : g.w - 48;
  g.seq(
    2,
    2,
    [plural(d.epics.length, 'epic'), '', 1],
    '  ',
    S.filter
      ? [filterText(S.filter), Y]
      : late
        ? `${late} will miss ${late > 1 ? 'their' : 'its'} date${g.w < 118 ? '' : ' at the usual pace'}`
        : 'all on track at the usual pace',
  );
  if (g.wide)
    g.right(
      g.R,
      2,
      [I.run + ' ', M],
      ['today   ', g_],
      ['█', G],
      [' done   ', g_],
      ['░ left   ', g_],
      ['▒', R],
      [' past the date   ', g_],
      I.flag,
      [' target date', g_],
    );
  g.box(
    0,
    4,
    g.w,
    TH,
    'Epics',
    d.epics.length > fit ? `${i + 1} of ${d.epics.length}` : 'a adds one, C shows finished ones',
    f === 0,
  );
  strip(g, d, sx, 5, step, sw, list);
  list.forEach((q, n) => {
    const j = n + from,
      y = 6 + step * n,
      z = epic(d, q);
    if (j === i) {
      g.fill(1, y, 33, 'black');
      g.fill(g.wide ? g.w - 21 : g.w - 12, y, g.wide ? 20 : 11, 'black');
      g.put(1, y, '▌', f === 0 ? M : g_);
    }
    g.seq(3, y, [I.epic, M], ' ', [cut(q.n, 18), '', j === i]);
    g.right(33, y, [z.empty ? 'new' : `${z.done} of ${z.total}`, g_]);
    const tag = q.teams ? (q.teams.length > 1 ? `${q.teams.length} teams` : `with ${q.teams[0]}`) : '';
    if (tag && g.wide) g.put(g.w - 25, y, tag, g_);
    const [lt, ...lc] = lateText(z, q);
    g.right(g.R, y, [
      g.wide
        ? lt
        : lt.replace(' weeks late', 'w late').replace(' week late', 'w late').replace('no items yet', 'empty'),
      ...lc,
    ]);
  });
  g.box(0, YB, LW, BH, e.n, `${s.left.length + (e.other || 0)} left, ${s.pts} pts`, f === 1);
  const lines = s.left
    .filter((k) => passes(S, k))
    .map((k, j) => {
      const p = placeOf(d, k),
        m = p === 'backlog' && d.items[k].pts != null ? [`Backlog`, g_] : place(d, p);
      return [(y) => row(g, d, 1, y, LW - 2, k, [m], f === 1 && j === at(S, 1)), f === 1 && j === at(S, 1)];
    });
  if (e.other && !S.filter) lines.push([(y) => g.seq(3, y, [I.story, C], ' ', [cut(awayText(e), LW - 6), g_])]);
  if (!lines.length)
    g.put(
      3,
      YB + 2,
      s.left.length
        ? 'Nothing in it matches the filter.'
        : s.empty
          ? f === 1
            ? 'Nothing here yet. a adds the first item.'
            : 'Nothing here yet. l and then a adds the first item.'
          : 'Everything in this epic is done.',
      g_,
    );
  const tiny = BH < 9;
  if (!g.wide && !s.empty)
    g.seq(
      3,
      YB + 1,
      ['Ends ', g_],
      [dstr(s.end), s.over > 0 ? R : ''],
      [e.goal ? (s.over > 0 ? lateWord(s) : `, its date is ${dstr(e.goal)}.`) : ', no date yet.', g_],
    );
  scroll(g, lines, g.wide && tiny ? YB + 1 : YB + 2, BH - (g.wide ? (tiny ? 2 : 5) : tiny ? 3 : 5));
  if (!tiny) g.seq(3, YB + BH - 2, [I.ok + ' ', G], [`${s.done} done`, g_]);
  const x = lateBy(d, e);
  b.box(X, YB, RW, BH, s.empty ? 'New epic' : x ? 'Why it is late' : e.goal ? 'On track' : 'No date yet');
  b.end = YB + BH - 1;
  if (s.empty) {
    b.put(X + 2, YB + 2, 'To fill it, add items to it here, or press', g_);
    b.seq(X + 2, YB + 3, ['e', M, 1], [' on any item in the backlog.', g_]);
    b.seq(
      X + 2,
      YB + 5,
      ...(e.goal
        ? [['Its date is ', g_], dstr(e.goal), ['.', g_]]
        : [
            ['t', M, 1],
            [' gives it a target date', g_],
          ]),
    );
  } else if (!e.goal) {
    b.seq(X + 2, YB + 2, ['Ends ', g_], [dstr(s.end), '', 1], [' at the usual pace.', g_]);
    b.seq(X + 2, YB + 3, ['t', M, 1], [' gives it a target date', g_]);
  } else if (!x) {
    b.seq(
      X + 2,
      YB + 2,
      ['Ends ', g_],
      [dstr(s.end), G, 1],
      [s.over ? `, ${plural(-s.over, 'day')} before its date.` : ', right on its date.', g_],
    );
    b.put(X + 2, YB + 3, `Its date is ${dstr(e.goal)}.`, g_);
  } else {
    b.seq(X + 2, YB + 2, ['Ends ', g_], [dstr(s.end), R, 1], [lateWord(s), g_]);
    const n = x.after.length;
    if (n)
      b.put(
        X + 2,
        YB + 3,
        n > 3
          ? `${n} items end after it, the first three:`
          : `${plural(n, 'item')} ${n > 1 ? 'end' : 'ends'} after it:`,
        g_,
      );
    x.after.slice(0, 3).forEach((k, i) => {
      const it = d.items[k];
      b.seq(X + 2, YB + 4 + i, [I[it.kind], KIND[it.kind]], ' ', [k, g_], ' ', cut(it.title, RW - 33));
      b.right(X + RW - 2, YB + 4 + i, [place(d, placeOf(d, k))[0], ''], [`, ${dstr(x.end(k))}`, g_]);
    });
    if (x.stuck.length)
      b.seq(
        X + 2,
        YB + 7,
        [I.block + ' ', R],
        [cut(x.stuck.join(', '), RW - 14), ''],
        [x.stuck.length > 1 ? ' are blocked' : ' is blocked', g_],
      );
  }
  if (BH > 10) b.seq(X + 2, YB + BH - 3, ['Owner ', g_], [e.who === 'you' ? 'you' : e.who || 'nobody yet', '']);
  const rp = [...new Set(s.left.flatMap((k) => reposOf(d, k)))];
  if (rp.length && BH > 10) b.seq(X + 2, YB + BH - 2, ['Repositories ', g_], cut(rp.join(', '), RW - 17));
  hints(
    g,
    g.h - 3,
    f === 0
      ? 'j/k epic, enter open, l its items, a new epic, w owner, r rename, t dates, x finish, ? all keys'
      : 'j/k item, h back, enter open, a add item, m move to, p points, w who, / find, : command, ? all keys',
  );
}

// ---- 5 Issues ---------------------------------------------------------------------------------
const repoText = (d, k, n, none = '') => {
  const l = reposOf(d, k);
  return !l.length ? none : l.length === 1 ? cut(l[0], n) : cut(`${l.length} repos`, n);
};
function issueRow(g, d, x, y, w, r, sel) {
  if (r.t === 'new' || r.t === 'sent') {
    const z = r.s,
      n = z ? sentOf(d, z) : r.n,
      no = n.back ? ' denied' : '';
    if (sel) g.sel(x, y, w);
    g.seq(
      x + 2,
      y,
      [I[n.kind], KIND[n.kind]],
      ' ',
      [n.id.padEnd(6), sel ? '' : g_],
      '  ',
      [cut(n.title, w - 36 - len(no)), '', sel],
      [no, R],
      ...prioMark(n),
    );
    g.put(x + w - 20, y, z ? z.team : n.repo || '', g_);
    g.right(x + w - 1, y, z ? [z.st === 'taken' ? 'taken' : 'waiting', z.st === 'taken' ? G : Y] : [n.from, g_], [
      (z ? z.took || z.age : n.age).padStart(4),
      g_,
    ]);
    return;
  }
  const it = d.items[r.k],
    p = placeOf(d, r.k);
  if (sel) g.sel(x, y, w);
  g.seq(
    x + 2,
    y,
    MARKED.includes(r.k) ? [I.boxed, Y] : [I[it.kind], KIND[it.kind]],
    ' ',
    [r.k, sel ? '' : g_],
    '  ',
    [cut(it.title, w - 35 - lenOf(dueMark(d, r.k))), '', sel],
    ...prioMark(it),
    ...dueMark(d, r.k),
  );
  g.put(x + w - 20, y, repoText(d, r.k, 9), g_);
  g.right(x + w - 1, y, NOW.includes(p) && p !== 'done' && !flowing(d) ? [`Sprint ${d.now.no}`, ''] : place(d, p));
}
const issueGroups = (S) => {
  const l = listOf({ ...S, tab: 4 }, 0),
    d = S.d;
  return [
    ['Inbox', Y, l.filter((x) => x.t === 'new')],
    ['Sent', C, l.filter((x) => x.t === 'sent')],
    ['Open', '', l.filter((x) => x.k && placeOf(d, x.k) !== 'done')],
    [flowing(d) ? 'Fixed' : 'Fixed this sprint', G, l.filter((x) => x.k && placeOf(d, x.k) === 'done')],
  ];
};
const outText = (n) => (n.own ? ['Close it for good', ''] : ['Deny it', 'with a reason']);
const outNote = (n) =>
  n.own ? 'It keeps its number, text and subtasks.' : `Denied, it goes back to team ${n.from}'s Inbox.`;
function sentPanel(g, d, z, x, y) {
  // what you can do with something you sent
  if (z.st === 'taken') {
    g.seq(x, y, [I.ok + ' ', G], [`Team ${z.team} took it`, '', 1], [`, ${ago(z.took)}`, g_]);
    g.put(x, y + 2, 'It is theirs now, so', g_);
    g.put(x, y + 3, "you can't undo it.", g_);
    g.seq(x, y + 5, ['x', M, 1], ['  take it off this list', g_]);
    return;
  }
  g.seq(x, y, [I.clock + ' ', Y], [`Waiting for ${z.team}`, '', 1]);
  g.seq(x, y + 2, ['x', M, 1], ['  take it back', g_]);
  if (yours(d.org).includes(z.team)) {
    g.put(x, y + 4, `You are in ${z.team} too.`, g_);
    g.seq(x, y + 5, ['S', M, 1], ['  opens it, to answer', g_]);
    return;
  }
  g.put(x, y + 4, 'Only in this prototype:', g_);
  g.put(x, y + 5, `answer as team ${z.team}`, g_);
  g.seq(x, y + 7, ['T', M, 1], ['  take it', g_]);
  g.seq(x, y + 8, ['D', M, 1], ['  deny it', g_]);
}
const histAll = (d, k) => {
  const it = d.items[k];
  return [[it.made[0], it.made[0].startsWith('Team ') ? 'sent it' : 'made it', '', it.made[1]], ...(it.hist || [])];
};
function history(g, d, n, x, y, w, max) {
  // the newest that fit, oldest first
  const h = histOf(d, n).map(([who, what, why, a]) => [
    [[who, '', 1], ` ${what}`, [`, ${ago(a)}`, g_]],
    ...wrap(why || '', w - 2).map((t) => ['  ', t]),
  ]);
  while (h.length && h.flat().length + 1 > max) h.shift();
  if (!h.length) return y;
  g.put(x, y++, 'History', '', 1);
  for (const l of h.flat()) g.seq(x, y++, ...l);
  return y;
}
function issues(g, S) {
  const d = S.d,
    [, b, LW, X, RW] = two(g, 0, 48, 0.4),
    E = X + RW - 2,
    bot = g.wide ? g.B - 1 : g.B - 3,
    k_ = Math.min(g.low, 5),
    more = bot > 24,
    gr = issueGroups(S),
    cur = listOf(S)[at(S)],
    same = (a, b) => b && a.t === b.t && (a.t === 'new' ? a.n === b.n : a.t === 'sent' ? a.s === b.s : a.k === b.k),
    s = sprint(d),
    n = gr[0][2].length;
  if (!others(d).length) g.seq(2, 2, ['Issues of the team', '', 1]);
  else
    g.seq(
      2,
      2,
      [n ? `${n} in the Inbox` : d.news.length ? `${d.news.length} in the Inbox` : 'The Inbox is empty', '', 1],
      '  ',
      !n && d.news.length ? 'the filter hides them' : n ? `need${n === 1 ? 's' : ''} a decision` : '',
    );
  g.right(
    g.R,
    2,
    [`${gr[2][2].length} open`, '', 1],
    [`   ${gr[3][2].length} ${flowing(d) || !g.wide ? 'fixed' : 'fixed this sprint'}`, g_],
    ...(g.wide
      ? [
          ['   ', g_],
          [I.up + ' ', R],
          ['high priority', g_],
        ]
      : []),
  );
  g.box(0, 4, LW, bot - 3, 'Issues', S.filter ? filterText(S.filter) : 'everyone, all repositories', true);
  const lines = [];
  for (const [t, c, rs] of gr) {
    if (!rs.length) continue;
    if (lines.length) lines.push([null]);
    lines.push([(y) => g.put(3, y, t, c, 1)]);
    for (const r of rs) lines.push([(y) => issueRow(g, d, 1, y, LW - 2, r, same(r, cur)), same(r, cur)]);
  }
  if (!lines.length) g.put(3, 6, 'Nothing here.', g_);
  scroll(g, lines, more ? 6 : 5, bot - (more ? 11 : 5));
  if (more) g.line(1, bot - 4, LW - 2);
  if (more)
    (others(d).length
      ? wrap(
          'The Inbox holds what other teams send you. Take it, send it on, or deny it. m then t sends work to another team.',
          LW - 5,
        )
      : [
          'Every bug of the team, by where it is.',
          d.org.jira
            ? 'Handing work to another team is done in Jira.'
            : 'With more teams, what they send you comes in here too.',
        ]
    )
      .slice(0, 3)
      .forEach((t, i) => g.put(3, bot - 3 + i, t, g_));
  if (!g.wide && cur) {
    const q = cur.s ? sentOf(d, cur.s) : cur.n || d.items[cur.k],
      id = cur.k || q.id;
    if (cur.n) {
      below(g, bot + 1, [q.back ? 'What now with ' : 'Where should ', g_], [id, '', 1], [q.back ? '?' : ' go?', g_]);
      g.seq(
        2,
        bot + 2,
        ...[
          ...(flowing(d)
            ? [['ms', 'To do']]
            : [
                ['ms', 'this sprint'],
                ['mn', 'next'],
              ]),
          ['mb', 'backlog'],
          ...(others(d).length ? [['mt', 'a team']] : []),
          ['x', q.own ? 'close' : 'deny'],
        ].flatMap(([k, t]) => [
          [k, M, 1],
          [` ${t}   `, g_],
        ]),
      );
    } else {
      below(g, bot + 1, [id, '', 1], `  ${q.title}`);
      below(g, bot + 2, [
        cur.s
          ? `Sent to team ${cur.s.team}, ${ago(cur.s.age)}`
          : `${q.who || 'nobody yet'}, ${q.epic ? `epic ${q.epic}` : 'no epic'}, priority ${prioText(q)[0]}`,
        g_,
      ]);
    }
  }
  if (cur && g.wide) {
    b.end = bot;
    const z = cur.s,
      q = z ? sentOf(d, z) : cur.n || d.items[cur.k],
      id = cur.k || q.id,
      old = (a) => (a === 'now' ? 'just now' : a.endsWith('d') ? `${plural(parseInt(a), 'day')} old` : `${a} old`),
      say = q.back
        ? [`Team ${q.back.team} denied it`, q.age, q.back.why]
        : notes(d, id).length && k_ < 4
          ? ((c) => [c.who, ago(c.t), c.text.replace(/\n+/g, ' ')])(notes(d, id).at(-1))
          : null;
    b.end++;
    b.box(X, 4, RW, bot - 3, id, z ? 'Sent' : cur.n ? old(q.age) : place(d, spot(d, id))[0]);
    b.end--;
    b.seq(X + 2, 6, [I[q.kind], KIND[q.kind]], ' ', [cut(q.title, RW - 6), '', 1]);
    if (z) b.seq(X + 2, 7, [I.user + ' ', g_], ['to team ', g_], z.team, [`, ${ago(z.age)}`, g_]);
    else if (cur.n)
      b.seq(X + 2, 7, [I.user + ' ', g_], `team ${q.from}`, [
        `   ${q.back ? 'denied and sent back' : `sent ${ago(q.age)}`}`,
        g_,
      ]);
    else {
      const rs = reposOf(d, id).join(', ');
      b.seq(X + 2, 7, ...(rs ? [[I.branch + ' ', g_], cut(rs, RW - 24), '   '] : []), [q.who || 'nobody yet', g_]);
    }
    let y = describe(b, X + 2, 9, q.text, RW - 4, Math.max(1, (say ? 4 : 6) - k_), -1, 'enter') + 1;
    if (say) {
      b.seq(X + 2, y, [I[q.back ? 'fail' : 'at'] + ' ', q.back ? R : C], [say[0], '', 1], [`  ${say[1]}`, g_]);
      const w = wrap(say[2], RW - 6);
      w.slice(0, 2).forEach((t, i) => b.put(X + 4, y + 1 + i, i && w.length > 2 ? cut(t + ' ' + w[2], RW - 6) : t));
    }
    {
      const due = q.due ? ['   Due ', g_] : '',
        used = 10 + len(prioText(q)[0]) + 8 + (q.due ? 7 + len(dueWord(d, q)) : 0);
      b.seq(
        X + 2,
        17 - k_,
        ['Priority  ', g_],
        prioText(q),
        ...(due ? [due, [dueWord(d, q), dueColor(d, q)]] : []),
        ['   Epic ', g_],
        [cut(q.epic || 'none yet', RW - 4 - used), q.epic ? '' : g_],
      );
    }
    b.line(X + 1, 18 - k_, RW - 2);
    if (z) sentPanel(b, d, z, X + 2, 19 - k_);
    else if (cur.n) {
      b.put(X + 2, 19 - k_, q.back ? 'What now?' : 'Where should it go?', '', 1);
      [
        ...(flowing(d)
          ? [['ms', 'To do, on the board', plural(d.todo.length, 'item'), g_]]
          : [
              ['ms', 'This sprint', ...(d.now.idle ? ['none is running', g_] : paceText(s.behind))],
              ['mn', 'Next sprint', ...(d.plans.length ? freeText(freeIn(d, 1)) : ['none planned', g_])],
            ]),
        ['mb', 'Backlog', plural(d.backlog.length, 'item'), g_],
        ...(others(d).length ? [['mt', 'Another team', othersText(d), g_]] : []),
        ['x', ...outText(q), g_],
      ].forEach(([k, t, no, c], i) => {
        b.seq(X + 2, 21 - k_ + i, [k.padEnd(4), M, 1], t);
        b.right(E, 21 - k_ + i, [no, c]);
      });
      b.put(X + 2, 28 - k_, outNote(q), g_);
    } else
      [
        ['enter', 'open'],
        ['d', 'edit the description'],
        ['m', others(d).length ? 'move it, or send it to a team' : 'move it'],
        ['w', 'give it to someone'],
        ['x', 'close it'],
      ].forEach(([k, t], i) => b.seq(X + 2, 20 - k_ + i, [k.padEnd(7), M, 1], [t, g_]));
  }
  hints(
    g,
    g.h - 3,
    cur && cur.s
      ? `j/k move, enter open, x ${cur.s.st === 'taken' ? 'take it off the list' : 'take it back'}, a add, f filter, / find, : command, u undo, ? all keys`
      : `j/k move, enter open, m move, x ${cur && cur.n && !cur.n.own ? 'deny' : 'close'}, i priority, e epic, ${cur && cur.n ? 'c comments, ' : 'd describe, t type, '}f filter, ? all keys`,
  );
}

// ---- 6 Dev ------------------------------------------------------------------------------------
function nav(g, S) {
  const big = g.wide,
    c = ['', S.d.prs.length, tm(S.d).repos.length, S.d.vulns.length, ''];
  let x = big ? 1 : 0;
  VIEWS.forEach((t, i) => {
    if (!viewsOf(S.org).includes(i)) return;
    const on = i === S.view,
      bg = on ? 'black' : '';
    if (!big)
      t = { 'Pull requests': 'PRs', Repositories: 'Repos', Vulnerabilities: 'Vulns', Deployments: 'Deploys' }[t] || t;
    x = g.put(x, 2, ` ${t}`, on ? '' : g_, on, bg);
    x = g.put(x, 2, c[i] === '' ? ' ' : ` ${c[i]} `, on ? M : g_, 0, bg) + 1;
  });
  if (big) g.right(g.R, 2, [I.repo + ' ', g_], [`${tm(S.d).repos.length} of 342 repos`, g_]);
  else g.right(g.w - 1, 2, [plural(tm(S.d).repos.length, 'repo'), g_]);
}
function prRow(g, x, y, w, p, on, key) {
  if (on) g.sel(x, y, w);
  g.put(x + 2, y, prName(p), on ? '' : g_);
  g.put(
    x + Math.max(14, len(prName(p)) + 3),
    y,
    cut(p.title, (key ? w - 34 : w - 7 - len(prWait(p))) - Math.max(14, len(prName(p)) + 3)),
    '',
    on,
  );
  if (key) g.put(x + w - 33, y, p.item || 'no item', g_);
  g.right(x + w - 1, y, [prWait(p), p.c], [p.age.padStart(5), '', 1]);
}
function prLines(g, S, w, key) {
  const d = S.d,
    cur = d.prs[at(S)],
    lines = [];
  for (const [id, t, c] of GROUPS) {
    const rs = d.prs.filter((p) => p.group === id);
    if (!rs.length) continue;
    if (lines.length) lines.push([null]);
    lines.push([(y) => g.seq(3, y, [t, c, 1], [`  ${rs.length}`, g_])]);
    for (const p of rs) lines.push([(y) => prRow(g, 1, y, w, p, p === cur, key), p === cur]);
  }
  if (d.bots.length) {
    const on = at(S) === d.prs.length;
    if (lines.length) lines.push([null]);
    lines.push([
      (y) => {
        if (on) g.sel(1, y, w);
        g.seq(3, y, [I.bot + '  ', g_], [`${plural(d.bots.length, 'update')} from bots`, '', on]);
        if (w > 56) g.right(w, y, [`${d.bots.filter((b) => b.st === 'ok').length} passed their checks`, g_]);
      },
      on,
    ]);
  }
  return lines;
}
const prCount = (d) => {
  const n = d.prs.filter((p) => !p.item).length;
  return `${d.prs.length} in ${new Set(d.prs.map((p) => p.repo)).size} repos${n ? `, ${n} without an item` : ''}`;
};
const LANES = [
    ['coding', B, '▒'],
    ['waiting for review', Y, '░'],
    ['in review', Y, '▓'],
    ['waiting to deploy', G, '▒'],
  ],
  laneOf = (d, l) => (ships(d.org) ? l : l.slice(0, 3)),
  sum = (l) => l.reduce((a, b) => a + b, 0),
  slower = (n, p = '') => (n > 0 ? [`${n}h ${p || 'slower'}`, R, 1] : [`${-n}h ${p || 'faster'}`, G, 1]);
function flow(g, d, y, x, k) {
  [
    ['Before', laneOf(d, tm(d).before)],
    ['Now', laneOf(d, tm(d).now)],
  ].forEach(([t, r], j) => {
    const big = g.wide;
    g.put(big ? 2 : 1, y + j, t, g_);
    let p = x;
    r.forEach((v, i) => {
      const w = Math.round(v * k);
      g.put(p, y + j, (j ? LANES[i][2] : '━').repeat(w), LANES[i][1]);
      p += w;
    });
    g.right(big ? g.R : g.w - 1, y + j, [`${r.reduce((a, b) => a + b)}h`, j ? '' : g_, j]);
  });
}
const dueText = (v) => (v.due === 'tomorrow' ? ['due ', v.due, R] : ['due in ', v.due, v.left < 7 ? Y : '']);
const known_ = (T) => sum(T.now);
const old_ = (r) => parseInt(r.age) * { m: 1, h: 60, d: 1440 }[r.age.slice(-1)],
  released = (r) => [r.stage, r.live].find((v) => /^v\d/.test(v || '')) || '',
  releases = (d) =>
    tm(d)
      .repos.filter(released)
      .sort((a, b) => old_(a) - old_(b)); // Forgejo: the newest release first
function overview(g, S) {
  const d = S.d,
    T = tm(d),
    [, b, LW, X, RW] = two(g, 0, 48, 0.4),
    E = X + RW - 2,
    top = g.wide ? 9 : known_(T) ? 8 : 7,
    end = g.wide ? g.B : g.B - 3,
    go = ships(d.org),
    end_ = go ? 'production' : 'merge',
    k = (2 * (g.w - 20)) / (go ? 100 : 84),
    V = scans(d.org) && !g.low,
    D = g.low < 9,
    more = g.h - 34,
    known = known_(T);
  nav(g, S);
  if (known) {
    g.seq(
      2,
      4,
      [`Pull requests wait ${T.now[1]} hours for a first review`, '', 1],
      [g.wide ? `  commit to ${end_}, 30 day average` : '', g_],
    );
    g.right(g.wide ? g.R : g.w - 1, 4, slower(sum(laneOf(d, T.now)) - sum(laneOf(d, T.before))), [
      g.w < 76 ? '' : ' than before',
      g_,
    ]);
    flow(g, d, 5, 9, k);
  } else {
    g.put(2, 4, 'How long a change takes shows here once a few are merged', '', 1);
    g.put(2, 5, `From the first commit to ${end_}, and where it waits.`, g_);
  }
  let x = 9;
  if (known && g.wide)
    laneOf(d, LANES).forEach(([t, c], i) => {
      const h = T.now[i],
        e = h - T.before[i];
      if (d.team === 'web' && g.w < 140) x = 9 + [0, 14, 43, 60][i];
      const p = g.seq(x, 7, [`${h}h`, c, 1], [' ' + t, g_]);
      if (i === 1) g.put(p, 7, `  ${e > 0 ? '+' : ''}${e}h`, e > 0 ? R : G, 1);
      x = Math.max(x + Math.round(h * k), g.wide && g.w < 120 ? (e ? p + 6 : p + 2) : 0);
    });
  g.box(0, top, LW, end - top + 1, 'Open pull requests', prCount(d), true);
  scroll(g, prLines(g, S, LW - 2), g.wide ? top + 2 : top + 1, end - top - (g.wide ? 2 : 1));
  const pace = go ? T.pace : T.pace.filter(([t]) => /^(Cycle|Items)/.test(t));
  b.box(X, 9, RW, go ? 7 : 4, 'Pace', 'last 8 weeks');
  if (!known) b.put(X + 2, 10, 'Nothing is merged yet', g_);
  pace.forEach(([t, v, sp, e, c], i) => {
    b.put(X + 2, 10 + i, t, g_);
    b.right(X + 23, 10 + i, [v, '', 1]);
    b.put(X + 26, 10 + i, sp, c === R ? c : g_);
    b.right(E, 10 + i, [e, c]);
  });
  if (!go) {
    const l = releases(d),
      n = Math.max(0, end - 14);
    b.box(X, 13, RW, end - 12, 'Latest releases', `${l.length}`);
    if (!l.length) b.put(X + 2, 14, 'Nothing is released yet', g_);
    l.slice(0, n).forEach((q, i) => {
      b.put(X + 2, 14 + i, q.n);
      b.right(E - 8, 14 + i, [released(q), g_]);
      b.right(E, 14 + i, [q.age, g_]);
    });
  }
  if (D && go) b.box(X, 16, RW, V ? 7 : end - 15, 'Deployments', `${sum(T.week)} this week`);
  const ws = go ? deployOrder(d).filter((r) => d.wait[r.n]) : [];
  ws.slice(0, D ? 4 : 0).forEach((r, i) => {
    const [ic, c, t] =
      r.n === 'billing'
        ? ['fail', R, 'v3.3.0 failed, v3.2.0 live']
        : r.n === 'auth'
          ? ['sync', B, 'v1.9.3 going out now']
          : ['clock', Y, `${d.wait[r.n]} merged, not live yet`];
    b.seq(X + 2, 17 + i, [I[ic], c], '  ', [r.n.padEnd(9), '', 1], t);
    b.right(E, 17 + i, [r.age, g_]);
  });
  if (D && go)
    b.seq(X + 2, 21, [I.ok, G], '  ', [
      ws.length
        ? `${T.repos.length - ws.length} other repos are up to date`
        : T.repos.length > 1
          ? `All ${T.repos.length} repos are up to date`
          : 'Everything merged is live',
      g_,
    ]);
  if (!V && D && go)
    deployOrder(d)
      .filter((q) => !d.wait[q.n])
      .slice(0, end - 22)
      .forEach((q, i) => {
        b.put(X + 5, 22 + i, q.n);
        b.right(E - 8, 22 + i, [q.live, g_]);
        b.right(E, 22 + i, [q.age, g_]);
      });
  if (V) b.box(X, 23, RW, end - 22, 'Vulnerabilities', 'by deadline');
  const vs = d.vulns.filter((v) => v.due).slice(0, V ? 4 + more : 0);
  vs.forEach((v, i) => {
    const [w1, w2, wc] = dueText(v);
    b.seq(
      X + 2,
      24 + i,
      [I.shield, SEV[v.sev]],
      '  ',
      [v.name.padEnd(14), '', 1],
      [plural(v.repos.length, 'repo'), g_],
    );
    b.right(E, 24 + i, [/^\d|tom/.test(w2) ? w1 : 'due ', g_], [w2, wc]);
  });
  if (V && d.vulns.length > vs.length)
    b.put(
      X + 5,
      Math.min(end - 1, 25 + vs.length + (more ? 0 : 9)),
      `${d.vulns.length - vs.length} more${vs.length > 3 && vs[vs.length - 1].left < 40 ? ', none due before February' : ''}`,
      g_,
    );
  if (!g.wide) {
    const [z] = go ? [] : releases(d);
    if (!go)
      below(
        g,
        g.B - 2,
        [I.ship + ' ', z ? G : g_],
        [z ? `${z.n} ${released(z)}` : 'Nothing is released yet', '', 1],
        [z ? `   released ${z.age} ago` : '', g_],
      );
    else
      below(
        g,
        g.B - 2,
        [I.ship + ' ', ws.length ? R : G],
        [
          ws.length
            ? `${ws[0].n}${ws[0].n === 'billing' ? ' v3.3.0 failed' : ' is not live yet'}`
            : 'Everything merged is live',
          '',
          1,
        ],
        [ws.length > 1 ? `   ${ws.length - 1} more not live` : '', g_],
      );
    const v = d.vulns.find((q) => q.due);
    if (scans(d.org))
      below(
        g,
        g.B - 1,
        [I.shield + ' ', v ? SEV[v.sev] : G],
        [v ? `${v.name} ${dueText(v).slice(0, 2).join('')}` : 'Nothing has to be fixed', '', 1],
        [v ? `   ${d.vulns.length - 1} more to fix` : '', g_],
      );
  }
  hints(
    g,
    g.h - 3,
    'j/k move, h/l views, enter open, A approve, R ask for changes, M merge, w reviewer, n nudge, ? all keys',
  );
}
const DETAIL = {
  57: ['Sam', 6, 96, 84, 12, 3],
  412: ['you', 5, 48, 120, 18, 6],
  85: ['you', 9, 4, 210, 40, 9],
  91: ['Mira', 4, 2, 66, 9, 4],
  88: ['you', 11, 24, 340, 52, 14],
};
function prs(g, S) {
  const d = S.d,
    p = d.prs[at(S)],
    [, b, LW, X0, RW] = two(g, 0, 40, 1 / 3, 0),
    H = g.B - 3,
    E = RW - 4;
  nav(g, S);
  g.box(0, 4, LW, H, 'Whose turn is it', prCount(d), true);
  scroll(g, prLines(g, S, LW - 2, LW > 65), g.wide ? 6 : 5, H - (g.wide ? 3 : 2));
  if (!p) {
    hints(g, g.h - 3, d.bots.length ? 'j/k move, h/l views, enter open them, ? all keys' : 'h/l views, ? all keys');
    if (d.bots.length) {
      b.box(X0, 4, RW, H, 'Updates from bots');
      wrap(
        `Small updates that bots like ${d.org.git === 'GitHub' ? 'Dependabot' : 'Renovate'} open. They stay together here, so the list shows only what people wait for.`,
        E,
      ).forEach((t, i) => b.put(X0 + 2, 6 + i, t, g_));
    }
    return;
  }
  b.box(X0, 4, RW, H, prName(p));
  b.end = g.low ? g.B - 2 : g.B;
  const [by, code, wait, add, del, files] = DETAIL[p.n] || [
      prBy(d, p),
      3 + (p.n % 9),
      p.age.endsWith('d') ? 24 * parseInt(p.age) : parseInt(p.age),
      20 + (p.n % 90),
      p.n % 17,
      1 + (p.n % 7),
    ],
    X = X0 + 2,
    h = (n) => (n >= 24 ? `${Math.round(n / 24)}d` : `${n}h`),
    st = prState(p);
  b.put(X, 6, cut(p.title, E), '', 1);
  b.seq(X, 7, [`${by}${p.item ? ' for ' : ''}`, g_], p.item || '');
  b.put(
    X,
    9,
    p.group === 'review'
      ? p.who
        ? `Waiting for ${p.who === 'you' ? 'your review' : p.who}`
        : `${p.age.replace('d', ' days').replace('h', ' hours')} without a reviewer`
      : st[0][0].toUpperCase() +
          st[0].slice(1) +
          (p.group === 'ready' ? `, ${p.who === 'you' ? 'you' : p.who} can merge` : ''),
    st[1],
    1,
  );
  const a = Math.max(2, Math.min(E - 2, Math.round((E * code) / (code + wait))));
  b.put(X, 10, '▒'.repeat(a), B);
  b.put(X + a, 10, '░'.repeat(E - a), Y);
  b.seq(X, 11, [h(code), B, 1], [' coding   ', g_], [h(wait), Y, 1], [' waiting', g_]);
  const bad = p.note === 'checks',
    run = p.note === 'running';
  b.seq(
    X,
    13,
    ['Checks    ', g_],
    [I[bad ? 'fail' : run ? 'running' : 'ok'] + ' ', bad ? R : run ? Y : G],
    bad ? '1 of 6 failed' : run ? '4 of 6 passed' : '6 passed',
  );
  b.seq(X, 14, ['Size      ', g_], [`+${add}`, G], ' ', [`-${del}`, R], [` in ${plural(files, 'file')}`, g_]);
  b.seq(X, 15, ['Merges    ', g_], p.note === 'conflicts' ? ['conflicts with main', R] : 'no conflicts');
  if (p.group === 'review' && !p.who) {
    b.put(X, 17, 'Who could review', '', 1);
    asks(d, p)
      .slice(0, 4)
      .forEach(([n, c], i) =>
        b.seq(X, 18 + i, [I.user + ' ', C], [n.padEnd(8), '', 1], [c ? `${c} waiting already` : 'nothing waiting', g_]),
      );
    b.seq(X, 23, ['w', M, 1], [' asks one of them', g_]);
  } else {
    b.put(X, 17, 'Next step', '', 1);
    b.seq(
      X,
      18,
      ...(p.group === 'ready'
        ? [
            ['M', M, 1],
            [' merges it', g_],
          ]
        : p.who === 'you'
          ? p.group === 'review'
            ? [
                ['A', M, 1],
                [' approves it, ', g_],
                ['R', M, 1],
                [' asks for changes', g_],
              ]
            : [['Waits for its checks', g_]]
          : nudgeOn(d, p)
            ? [
                [I.bell + ' ', Y],
                [nudgeText(nudgeOn(d, p)), g_],
              ]
            : [
                ['n', M, 1],
                [` nudges ${p.who}`, g_],
              ]),
    );
  }
  if (g.low < 5) {
    b.end = g.B;
    b.line(X0 + 1, g.B - 3, RW - 2);
  } else b.end = 0;
  if (p.item) {
    const n = prsOf(d, p.item).length;
    b.put(
      X,
      g.B - 2,
      cut(
        n > 1
          ? `${p.item} ${ends_(d, p.item)} after ${n} merges`
          : openBr(d, p.item).length
            ? `${p.item} still has a branch in ${cut(openBr(d, p.item)[0].repo, 9)}`
            : `When it merges, ${p.item} ${ends_(d, p.item)}`,
        E,
      ),
      g_,
    );
  } else b.seq(X, g.B - 2, ['No item yet, ', g_], ['e', M, 1], [' links one', g_]);
  b.end = g.low < 5 ? g.B - 3 : g.B;
  if (p.ask) {
    b.put(X, 20, 'You asked for', g_);
    wrap(p.ask, E)
      .slice(0, 4)
      .forEach((t, i) => b.put(X, 21 + i, t));
  }
  hints(
    g,
    g.h - 3,
    'j/k move, h/l views, enter open, A approve, R ask for changes, M merge, w reviewer, n nudge, ? all keys',
  );
}
function prCard(g, S, o) {
  // the page of a pull request: what is needed to decide, and the keys to do it
  g.split = 1;
  const d = S.d,
    p = d.prs.find(sameP(o.at));
  if (!p) return;
  const [x, y] = popup(g, 88, 25, prName(p), 'q back', 4),
    L = x + 3,
    X = x + 58,
    [by, , , add, del, files] = DETAIL[p.n] || [prBy(d, p), 0, 0, 20 + (p.n % 90), p.n % 17, 1 + (p.n % 7)],
    [t, c, ic] = prState(p),
    it = d.items[p.item],
    bad = p.note === 'checks',
    run = p.note === 'running',
    id = prName(p);
  g.seq(L, y + 2, [I.pr, C], ' ', [cut(p.title, CT), '', 1]);
  g.put(
    L + 2,
    y + 3,
    `by ${by}, ${p.group === 'review' ? 'waiting' : 'like this'} for ${p.age.replace(/(\d+)([mhd])/, (q, n, u) => plural(+n, { m: 'minute', h: 'hour', d: 'day' }[u]))}`,
    g_,
  );
  g.seq(
    L,
    y + 5,
    [I[ic] + ' ', c],
    [
      p.group === 'review' && p.who
        ? `Waiting for ${p.who === 'you' ? 'your review' : p.who}`
        : p.group === 'ready'
          ? 'Approved, ready to merge'
          : t[0].toUpperCase() + t.slice(1),
      c,
      1,
    ],
    ...(p.group === 'author' ? [[`, ${by === 'you' ? 'your' : `${by}'s`} turn`, g_]] : []),
  );
  if (nudgeOn(d, p)) g.put(L + 2, y + 6, nudgeText(nudgeOn(d, p)), g_);
  let z = y + 8;
  g.put(L, z++, 'Item', '', 1);
  if (it) {
    row(g, d, x + 1, z++, CT + 5, p.item, [placeText(d, p.item)], false, false, false);
    const n = prsOf(d, p.item).length;
    g.put(
      L,
      z++,
      isDone(d, p.item)
        ? ''
        : n > 1
          ? `It ${ends_(d, p.item)} when all ${n} pull requests merge.`
          : openBr(d, p.item).length
            ? `It still has a branch in ${cut(openBr(d, p.item)[0].repo, 20)}.`
            : 'It is done when this merges.',
      g_,
    );
  } else g.seq(L, z++, ['None yet, ', g_], ['e', M, 1], [' picks one.', g_]);
  z = lastNote(g, d, L, z + 1, CT, id);
  if (p.ask) {
    g.put(L, z++, 'You asked for', '', 1);
    wrap(p.ask, CT)
      .slice(0, 3)
      .forEach((q) => g.put(L, z++, q));
  }
  const nx =
    p.group === 'ready'
      ? [['M', 'merge it']]
      : p.group === 'review' && by !== 'you'
        ? [
            ['A', 'approve it'],
            ['R', 'ask for changes'],
            ['w', p.who ? 'give it to someone else' : 'choose who reviews it'],
          ]
        : p.group === 'review'
          ? [['w', p.who ? 'ask someone else' : 'choose who reviews it']]
          : [];
  if (p.who && p.who !== 'you' && !nudged(d, p)) nx.push(['n', `nudge ${p.who}`]);
  nx.push(['b', 'check it out here'], ['o', 'read the code in the browser']);
  z = y + 21 - nx.length;
  g.put(L, z - 1, 'What you can do', '', 1);
  nx.forEach(([k, q], i) => g.seq(L, z + i, [k.padEnd(4), M, 1], q));
  g.seq(X, y + 2, ['Size      ', g_], [`+${add}`, G], ' ', [`-${del}`, R]);
  g.put(X + 10, y + 3, `in ${plural(files, 'file')}`, g_);
  g.seq(X, y + 4, ['Merges    ', g_], p.note === 'conflicts' ? ['has conflicts', R] : 'no conflicts');
  g.seq(
    X,
    y + 5,
    ['Reviewer  ', g_],
    p.group === 'review'
      ? [p.who || 'nobody yet', p.who ? '' : R]
      : p.note === 'changes'
        ? [p.ask ? 'you' : 'asked for more', '']
        : p.group === 'ready'
          ? ['approved', G]
          : ['not yet', g_],
  );
  g.seq(X, y + 7, ['Checks', '', 1]);
  ['Build', 'Types', 'Style', 'Unit tests', 'Browser tests', 'Licenses'].forEach((q, i) => {
    const s = bad && i === 4 ? ['fail', R, 'failed'] : run && i > 3 ? ['running', Y, 'running'] : ['ok', G, ''];
    g.seq(X, y + 8 + i, [I[s[0]] + ' ', s[1]], q.padEnd(14), [s[2], s[1]]);
  });
  hints(
    g,
    y + 22,
    `${it ? `enter open ${p.item}, ` : ''}e ${it ? 'change its item' : 'pick an item'}, c comments, u undo`,
    L,
  );
}
function repos(g, S) {
  const d = S.d,
    cur = at(S),
    T = tm(d),
    REPOS = T.repos,
    q = T.look,
    big = g.wide,
    note = g.low < 5,
    TB = note ? g.B - 6 : g.B,
    s = (g.w - 120) / 6,
    scan = scans(d.org) && g.w >= 76,
    go = ships(d.org),
    C_ = big
      ? [3, 20, 29, 46, 63, 81, 98].map((c, i) => c + Math.floor(s * i))
      : [3, 20, 0, 27, g.w < 76 ? 38 : 43, g.w < 76 ? 47 : 55, 68],
    clipped = (n, y, t, c) => g.put(3, y, cut(t, g.w - 6), c);
  nav(g, S);
  g.box(
    0,
    4,
    g.w,
    TB - 3,
    T.everyone ? 'Your repositories' : `Repositories of ${d.org.jira ? '' : 'team '}${d.team}`,
    `${REPOS.length}, trouble first`,
    true,
  );
  [
    'Repository',
    'Open',
    'Cycle time',
    big ? 'Main branch' : 'Main',
    ...(go ? [big ? 'Production' : 'Live', 'Not live'] : [big ? 'Latest release' : 'Release', '']),
    ...(scan ? [big ? 'Vulnerabilities' : 'Vulns'] : []),
  ].forEach((t, i) => C_[i] && g.put(C_[i], 5, t, g_));
  const room = TB - (note ? 11 : 9) - q,
    off = Math.max(0, Math.min(cur - q - room + 1, REPOS.length - q - room)),
    below = REPOS.length - q - room - off;
  if (q) g.put(3, 6, 'Needs a look', Y, 1);
  g.seq(3, q + 8, ['Quiet', G, 1], off ? [`  ${off} above`, g_] : '');
  if (below > 0) g.right(g.R, TB, [` ${below} more `, g_]);
  REPOS.forEach((r, i) => {
    if (i >= q && (i < q + off || i >= q + off + room)) return;
    const y = i < q ? 7 + i : 9 + i - off,
      on = i === cur,
      n = d.prs.filter((p) => p.repo === r.n).length,
      bad = r.n === 'billing',
      w = d.wait[r.n];
    if (on) g.sel(1, y, g.w - 2);
    g.put(3, y, cut(r.n, 16), '', on || i < q);
    g.right(C_[1] + 4, y, [n ? String(n) : '·', n ? '' : g_]);
    if (big) g.right(C_[2] + 4, y, r.cycle);
    if (big) g.put(C_[2] + 6, y, r.spark, T.look === 6 && [1, 2, 4].includes(i) ? R : g_);
    g.seq(C_[3], y, [I[bad ? 'fail' : 'ok'] + ' ', bad ? R : G], [bad ? 'failed' : 'passing', bad ? R : g_]);
    g.put(C_[4], y, go ? r.live : released(r) || '·', go || released(r) ? '' : g_);
    if (w && go)
      g.put(C_[5], y, r.n === 'auth' && w === 1 ? '1 going out' : `${w} merged`, r.n === 'auth' && w === 1 ? B : Y);
    let x = C_[6];
    if (scan && !big) {
      const k = d.vulns.filter((v) => v.repos.includes(r.n));
      if (k.length) g.put(x, y, String(k.length), SEV[Object.keys(SEV).find((z) => k.some((v) => v.sev === z))]);
    } else if (big)
      for (const s of Object.keys(SEV)) {
        const k = d.vulns.filter((v) => v.sev === s && v.repos.includes(r.n)).length;
        if (k) x = g.put(x, y, `${k} ${s}`, SEV[s]) + 1;
      }
  });
  if (note) {
    g.line(1, TB - 2, g.w - 2);
    g.seq(
      3,
      TB - 1,
      [I.github + ' ', g_],
      [
        cut(
          loose_(d)
            ? `Repositories where a branch or pull request carries a number of this ${d.org.jira ? 'board' : 'team'}, like ${T.key}-${d.org.jira ? 142 : 1}.`
            : T.everyone
              ? `Every repository where your role is ${roleName(d.org)}. acme has no GitHub teams, so everyone shares one.`
              : `Read from GitHub: every repository where acme/${d.team} has the role ${roleName(d.org)}.`,
          g.w - 8,
        ),
        g_,
      ],
    );
  }
  const r = REPOS[cur],
    n = d.prs.filter((p) => p.repo === r.n);
  if (note)
    g.box(
      0,
      TB + 1,
      g.w,
      6,
      r.n,
      T.made || (d.repoAdd || []).includes(r.n)
        ? (d.repoAdd || []).includes(r.n)
          ? 'added by hand'
          : 'from a branch'
        : r.n === 'server' && !T.everyone
          ? 'shared repository'
          : T.everyone
            ? ''
            : `only ${d.team}`,
    );
  if (!note);
  else if (r.n === 'server' && !T.everyone && !T.made) {
    if (!big) clipped(3, TB + 2, 'Shared with mobile. platform owns apps/members and packages/auth.', g_);
    else
      g.seq(
        3,
        TB + 2,
        [`Shared with ${d.org.jira ? 'board' : 'team'} `, g_],
        'mobile',
        ['. Its CODEOWNERS file says  platform owns ', g_],
        ['apps/members', C],
        [' and ', g_],
        ['packages/auth', C],
      );
    clipped(3, TB + 3, 'Only pull requests in those folders, or linked to a platform item, count here.', g_);
    clipped(
      3,
      TB + 4,
      'The other 23 open pull requests in server belong to other ' + (d.org.jira ? 'boards.' : 'teams.'),
      g_,
    );
  } else {
    g.put(
      3,
      TB + 2,
      n.length ? 'Open: ' + cut(n.map((p) => `#${p.n} ${p.title}`).join(', '), g.w - 16) : 'No open pull requests.',
      n.length ? '' : g_,
    );
    g.put(
      3,
      TB + 3,
      go ? `Last deployed ${r.age} ago.` : released(r) ? `Last released ${r.age} ago.` : 'No releases yet.',
      g_,
    );
    clipped(3, TB + 4, `A change takes ${r.cycle} from first commit to merge on average.`, g_);
  }
  hints(
    g,
    g.h - 3,
    `j/k move, h/l views, ${loose_(d) ? 'a add, x hide, ' : ''}o browser, / find, q overview, ? all keys`,
  );
}
function vulns(g, S) {
  const d = S.d,
    cur = d.vulns[at(S)],
    [, b, LW, X0, RW] = two(g, 0, 44, 0.36, 0),
    H = g.B - 3,
    note = g.low < 5;
  nav(g, S);
  g.box(0, 4, LW, H, 'What has to be fixed first', `${d.vulns.length}, by deadline`, true);
  const lines = [];
  for (const [t, c, f] of [
    ['Due this week', R, (v) => v.due && v.left < 7],
    ['Due in January', Y, (v) => v.left >= 7 && v.left < 41],
    ['Later', '', (v) => v.left >= 41],
    ['No deadline', g_, (v) => !v.due],
  ]) {
    const vs = d.vulns.filter(f);
    if (!vs.length) continue;
    if (lines.length) lines.push([null]);
    lines.push([(y) => g.seq(3, y, [t, c, 1], [`  ${vs.length}`, g_])]);
    for (const v of vs)
      lines.push([
        (y) => {
          const on = v === cur;
          if (on) g.sel(1, y, LW - 2);
          g.seq(3, y, [I.shield, SEV[v.sev]], ' ', [v.name, '', 1]);
          g.put(18, y, cut(v.why, LW - 48), on ? '' : g_);
          g.right(LW - 28, y, String(v.repos.length));
          g.put(LW - 27, y, v.repos.length > 1 ? 'repos' : 'repo', g_);
          g.put(LW - 20, y, ...fixText(v));
          g.right(LW - 2, y, [
            v.due.replace(' days', 'd').replace('tomorrow', '1d'),
            v.left < 2 ? R : v.left < 7 ? Y : v.left < 41 ? '' : g_,
            1,
          ]);
        },
        v === cur,
      ]);
  }
  scroll(g, lines, note ? 6 : 5, note ? H - 7 : H - 2);
  if (note) {
    g.line(1, g.B - 3, LW - 2);
    const q = setOf(d).days,
      t = (v) => ` ${q[v] ? plural(q[v], 'day') : 'none'}  `;
    if (LW > 70)
      g.seq(
        3,
        g.B - 2,
        ['Deadlines  ', g_],
        ['critical', R],
        [t('critical'), g_],
        ['high', Y],
        [t('high'), g_],
        ['medium', B],
        [t('medium'), g_],
        'low',
        [t('low').trimEnd(), g_],
      );
  }
  if (!cur) {
    g.put(3, 6, 'No open vulnerabilities.', g_);
    return;
  }
  const X = X0 + 2,
    v = cur,
    tot = setOf(d).days[v.sev];
  b.box(X0, 4, RW, H, v.name);
  b.end = g.B - (note ? 3 : 0);
  b.put(X, 6, cut(v.why, RW - 4), '', 1);
  b.seq(
    X,
    7,
    [v.sev, SEV[v.sev]],
    [tot ? `, found ${plural(Math.max(1, tot - v.left), 'day')} ago by Dependabot` : ', found by Dependabot', g_],
  );
  if (v.due) {
    const a = Math.max(1, Math.min(35, Math.round(36 * (1 - v.left / tot))));
    b.put(X, 9, `Due ${/^\d/.test(v.due) ? 'in ' : ''}${v.due}`, v.left < 2 ? R : v.left < 7 ? Y : '', 1);
    b.seq(X, 10, ['━'.repeat(a), M], [I.run, M, 1], ' ', ['╌'.repeat(36 - a), g_], ' ', I.flag);
  } else b.put(X, 9, 'No deadline', g_);
  b.put(
    X,
    12,
    v.repos.length === 1
      ? 'One repository'
      : `One problem, ${['', '', 'two', 'three', 'four'][v.repos.length]} repositories`,
    '',
    1,
  );
  const NUM = { gateway: 30, api: 416, worker: 71 };
  v.repos.forEach((r, i) => {
    const ok = i < v.ready,
      bad = !ok && v.failing;
    if (ok || bad)
      b.seq(
        X,
        13 + i,
        [I.pr + ' ', g_],
        `${r} #${v.name === 'openssl' ? NUM[r] : 100 + len(v.name) * 7 + i}`.padEnd(14),
        [ok ? 'checks passed' : 'checks failed', ok ? G : R],
      );
    else b.seq(X, 13 + i, [I.box + ' ', g_], r.padEnd(14), ['no fix yet', g_]);
  });
  b.put(X, 18, 'What you can do', '', 1);
  let y = 19;
  if (v.ready)
    b.seq(X, y++, ['M', M, 1], [v.ready > 1 ? `  merge the ${v.ready} fixes that pass` : '  merge the fix', g_]);
  b.seq(X, y++, ['a', M, 1], [v.item && placeOf(d, v.item) ? `  open ${v.item}` : '  add an item for the rest', g_]);
  b.seq(X, y++, ['w', M, 1], ['  give it to someone', g_]);
  b.seq(X, y++, ['x', M, 1], ['  accept the risk, with a reason', g_]);
  b.end = note ? g.B : 0;
  b.line(X0 + 1, g.B - 3, RW - 2);
  b.put(X, g.B - 2, v.repos.length > 1 ? 'Goes away when all of them are fixed' : 'Goes away when it is fixed', g_);
  hints(
    g,
    g.h - 3,
    'j/k move, h/l views, M merge fixes, a add an item, w who, x accept risk, C accepted ones, ? all keys',
  );
}
function deploys(g, S) {
  const d = S.d,
    l = deployOrder(d),
    cur = l[at(S)],
    w = l.filter((r) => d.wait[r.n]),
    ok = l.filter((r) => !d.wait[r.n]),
    [, b, LW, X0, RW] = two(g, 0, 46, 0.38, 0),
    H = g.B - 3,
    note = g.low < 5,
    last = note ? g.B - 3 : g.B;
  nav(g, S);
  g.box(0, 4, LW, H, 'What is live where', `${w.length} need${w.length === 1 ? 's' : ''} a look`, true);
  ['Repository', 'Staging', 'Production', 'Not live'].forEach((t, i) => g.put([3, 17, 31, LW - 18][i], 5, t, g_));
  if (w.length) g.put(3, 7, 'Needs a look', Y, 1);
  let y = w.length ? 8 : 6;
  for (const r of w) {
    if (r === cur) g.sel(1, y, LW - 2);
    const [ic, c, t] =
      r.n === 'billing' ? ['fail', R, 'v3.3.0 failed'] : r.n === 'auth' ? ['sync', B, 'v1.9.3 now'] : ['clock', Y, ''];
    g.put(3, y, cut(r.n, 13), '', 1);
    g.put(17, y, r.stage || '·');
    g.seq(31, y, [I[ic] + ' ', c], r.live);
    if (LW > 72) g.put(41, y, t, c);
    g.put(LW - 18, y, `${d.wait[r.n]} merged`, Y);
    g.right(LW - 2, y, [r.age, '', 1]);
    y++;
  }
  y++;
  g.seq(3, y++, ['Up to date', G, 1], [`  ${ok.length}`, g_]);
  const room = last - y,
    off = Math.max(0, Math.min(at(S) - w.length - room + 1, ok.length - room));
  if (ok.length > room) g.right(LW - 2, last, [` ${off ? `${off} above, ` : ''}${ok.length - room - off} more `, g_]);
  for (const r of ok.slice(off, off + room)) {
    if (r === cur) g.sel(1, y, LW - 2);
    g.put(3, y, cut(r.n, 13), '', r === cur);
    g.put(17, y, r.stage || '·', g_);
    g.seq(31, y, [I.ok + ' ', G], r.live);
    g.right(LW - 2, y, [r.age, g_]);
    y++;
  }
  if (note) g.line(1, g.B - 3, LW - 2);
  if (note) g.put(3, g.B - 2, 'Each repository keeps its own environments and names', g_);
  const n = d.wait[cur.n] || 0,
    X = X0 + 2,
    SH = Math.min(14, g.B - 16);
  b.box(X0, 4, RW, 13, n ? `Merged in ${cur.n}, not live` : cur.n, n ? String(n) : '');
  if (cur.n === 'api') {
    b.put(X, 6, 'v2.15.0 has been on staging for a day');
    b.put(X, 7, 'Two items say done, but users lack them', Y);
    [
      ['LA-118', 'api #405'],
      ['LA-133', 'api #407'],
    ].forEach(([k, p], i) => {
      b.seq(X, 9 + 2 * i, [I.story + ' ', C], [k, '', 1], [`  ${p}`, g_]);
      b.put(X + 2, 10 + 2 * i, d.items[k].title);
    });
    if (n > 2) b.put(X, 14, `and ${n - 2} more you merged just now`, g_);
  } else if (cur.n === 'billing') {
    b.put(X, 6, 'v3.3.0 failed an hour ago', R);
    b.put(X, 7, 'v3.2.0 is still live, so users see no change', g_);
  } else if (cur.n === 'auth') {
    b.put(X, 6, 'v1.9.3 is going out now', B);
    b.put(X, 7, 'started 2 minutes ago', g_);
  } else if (n) b.put(X, 6, `${plural(n, 'change')} merged, waiting for a deploy`);
  else {
    b.put(X, 6, 'Everything merged is live', G);
    b.put(X, 7, `last deployed ${cur.age} ago`, g_);
  }
  b.end = 17 + SH;
  b.box(X0, 17, RW, SH, 'Last 7 days', `${sum(tm(d).week)}${tm(d).bad ? ', 1 failed' : ''}`);
  b.end--;
  const top = SH > 13 ? 19 : 18;
  ['Wed', 'Thu', 'Fri', 'Sat', 'Sun', 'Mon', 'Today'].forEach((t, i) => {
    const v = tm(d).week[i],
      f = t === 'Today',
      bad = f && tm(d).bad;
    b.put(X, top + i, t, f ? '' : g_, f);
    let x = b.put(X + 7, top + i, '█'.repeat(4 * (bad ? v - 1 : v)), G);
    if (bad) {
      x = b.put(x, top + i, '████', R);
      b.put(x + 2, top + i, 'billing', R);
    }
    b.right(X0 + RW - 2, top + i, [v ? String(v) : '·', v ? '' : g_, f]);
  });
  if (SH > 13) b.put(X, 27, tm(d).was, g_);
  if (SH > 13) b.put(X, 28, 'A failed deploy is fixed in 40m on average', g_);
  hints(g, g.h - 3, 'j/k move, h/l views, o browser, / find, : command, q overview, ? all keys');
}

// ---- what opens on top -------------------------------------------------------------------------
function popup(g, w, h, title, note, y = Math.floor((g.h - h) / 2)) {
  const x = Math.floor((g.w - w) / 2);
  g.pop = { x, y, w, h };
  g.clear(x - 1, y, w + 2, h);
  g.box(x, y, w, h, title, note, true);
  return [x, y];
}
function overlay(g, S, o) {
  // drawn at its own size first, then made to fit the window
  if (o.t === 'view') return viewer(g, S, o);
  const v = new Grid(Math.max(g.w, 120), Math.max(g.h, 34, o.opts ? o.opts.length + 12 : 0));
  v.real = g;
  layer(v, S, o);
  const p = v.pop;
  if (!p) return;
  const rows =
      p.w > g.w - 2 || p.h > g.h - 1
        ? squeeze(v, p, Math.min(p.w, g.w - 2), g.h - 1)
        : v.c.slice(p.y, p.y + p.h).map((l) => l.slice(p.x, p.x + p.w)),
    w = rows[0].length,
    h = rows.length,
    x = Math.floor((g.w - w) / 2),
    y = v.h === g.h && h === p.h ? p.y : Math.max(0, Math.min(p.y, Math.floor((g.h - h) / 2)));
  g.last = { x, y, w, h };
  g.clear(x - 1, y, w + 2, h);
  rows.forEach((l, j) =>
    l.forEach((c, i) => {
      g.c[y + j][x + i] = c;
    }),
  );
}
// Cells of a popup that is too big for the window. First the gaps between texts shrink, then long lines wrap. Lines that don't fit scroll with the cursor, the keys at the bottom always stay.
const SPLIT = 57,
  EMPTY = [' ', '', '', 0],
  pad = (l, w) => [...l, ...Array(Math.max(0, w - l.length)).fill(EMPTY)].slice(0, w),
  used = (l) => l.findLastIndex((c) => c[0] !== ' ') + 1;
function columns(ls, w) {
  // lines with wide gaps are a table: take the same empty columns out of all of them, so that they stay under each other
  const row = (l) => /\S {4,}\S/.test(l.map((c) => c[0]).join('')),
    t = ls.filter(row);
  if (t.length < 2) return ls;
  const n = Math.max(...t.map(used)),
    free = Array.from({ length: n }, (q, i) => t.every((l) => !l[i] || l[i][0] === ' ')),
    out = new Set();
  let need = n - w;
  const first = free.indexOf(false);
  while (need-- > 0) {
    let best = 0,
      at = -1;
    for (let i = first, len_ = 0; i < n; i++) {
      if (out.has(i)) continue;
      len_ = free[i] ? len_ + 1 : 0;
      if (len_ > best) {
        best = len_;
        at = i;
      }
    }
    if (best < 3) break;
    out.add(at);
  }
  return ls.map((l) => (row(l) ? l.filter((c, i) => !out.has(i)) : l));
}
function narrow(l, wide, keys) {
  // one line in so many cells, as one or more lines
  const w = wide - 1,
    on_ = l.some((c) => c[0] === '▌');
  return narrower(l, l[1] && l[1][0] === '╌' ? wide : w, keys).map((q) =>
    q.length < wide ? [...q, on_ ? [' ', '', 'black', 0] : EMPTY] : q,
  );
}
function narrower(l, w, keys) {
  const n = used(l);
  if (n <= w) return [pad(l, w)];
  const on = l.some((c) => c[2] === 'black' && c[0] === '▌');
  if (l[1] && l.slice(0, n).every((c) => c[0] === '╌')) return [pad(l, w)];
  let at = -1,
    size = 0;
  for (let i = 1, a = -1; i < n; i++) {
    if (l[i][0] !== ' ') {
      a = -1;
      continue;
    }
    if (l[i - 1][0] !== ' ' && l.slice(0, i).some((c) => c[0] !== ' ')) a = i;
    if (a > 0 && i - a + 1 > size) {
      size = i - a + 1;
      at = a;
    }
  }
  if (!keys && size > 3) {
    const cut_ = Math.min(size - 2, n - w);
    l = [...l.slice(0, at), ...l.slice(at + cut_)];
    if (n - cut_ <= w) return [pad(l, w)];
    const tail_ = l.slice(at + 2, n - cut_),
      left = l.slice(0, Math.max(0, w - tail_.length - 1));
    if (left.length > 8 && at > left.length - 1) {
      left[left.length - 1] = ['…', ...left[left.length - 1].slice(1)];
      return [pad([...left, l[at + 1], ...tail_], w)];
    }
  }
  if (on) return [pad([...l.slice(0, w - 1), ['…', '', 'black', 0]], w)];
  const ind = l.findIndex((c) => c[0] !== ' '),
    out = [];
  if (ind > w >> 1) return [l.slice(n - w, n)]; // only something at the right edge
  let from = 0;
  const lead = l.slice(0, ind);
  while (from < used(l)) {
    const room = out.length ? w - ind : w;
    let to = from + room;
    if (to < used(l)) {
      let b = to;
      while (b > from + ind && !(l[b][0] === ' ' && (!keys || (l[b - 1][0] === ' ' && l[b - 2][0] === ' ')))) b--;
      if (b > from + ind) to = b;
    }
    out.push(pad(out.length ? [...lead, ...l.slice(from, to)] : l.slice(from, to), w));
    from = to;
    while (from < used(l) && l[from][0] === ' ') from++;
  }
  return out;
}
function squeeze(v, p, W, H) {
  const all = v.c.slice(p.y, p.y + p.h).map((l) => l.slice(p.x, p.x + p.w)),
    edge = (l) => {
      if (l.length <= W) return l;
      const n = l.length - W,
        i = l.findIndex((c, j) => j > 3 && c[0] === '─' && l[j + 1][0] === '─');
      let k = 0,
        j = i;
      while (l[j] && l[j][0] === '─') {
        j++;
        k++;
      }
      return k > n ? [...l.slice(0, i), ...l.slice(i + n)] : [...l.slice(0, W - 1), l[l.length - 1]];
    };
  const side = all[1][0],
    inner = all.slice(1, -1).map((l, i) => ({ l: l.slice(1, -1), keys: v.keys && v.keys.has(p.y + 1 + i) })),
    w = W - 2,
    foot = inner.filter((q) => q.keys).flatMap((q) => narrow(q.l, w, true)),
    body = inner.filter((q) => !q.keys).map((q) => q.l),
    tight = (ls, h) => {
      ls = ls.slice();
      while (ls.length && !used(ls[ls.length - 1])) ls.pop();
      if (ls.length > h && !used(ls[0])) ls.shift();
      for (let i = ls.length - 1; ls.length > h && i > 0; i--) if (!used(ls[i])) ls.splice(i, 1);
      return ls;
    };
  const view = (ls, h) => {
    ls = tight(ls, h);
    if (ls.length <= h) return ls;
    const s = ls.findIndex((l) => l.some((c) => c[0] === '▌' || c[2] === 'magenta')),
      top = s < 0 ? 0 : Math.max(0, Math.min(s - (h >> 1), ls.length - h)),
      out = ls.slice(top, top + h),
      more = ls.length - top - h;
    if (more && h > 2)
      out[h - 1] = pad(
        [...`  ${more + 1} more lines${s < 0 ? ' in a taller window' : ' below'}`].map((c) => [c, g_, '', 0]),
        ls[0].length,
      );
    return out;
  };
  const room = H - 2 - foot.length;
  let rows;
  if (v.split && p.w <= 90) {
    const cells = body.map((l) => [l.slice(0, SPLIT - 1), l.slice(SPLIT - 1)]),
      right = cells.map((c) => c[1]),
      lw = w - 29;
    if (lw >= 42) {
      const a = view(
          columns(
            cells.map((c) => c[0]),
            lw - 1,
          ).flatMap((c) => narrow(c, lw)),
          room,
        ),
        b = view(
          right.map((l) => pad(l, 29)),
          room,
        );
      rows = Array.from({ length: Math.max(a.length, b.length) }, (q, i) => [
        ...pad(a[i] || [], lw),
        ...pad(b[i] || [], 29),
      ]);
    } else {
      const facts = right.filter((l) => used(l)).map((l) => pad(l, 29)),
        cut_ = Math.min(Math.ceil(facts.length / 2), Math.max(3, room - 8)),
        half = cut_,
        hw = w >> 1,
        f = facts
          .slice(0, half)
          .map((l, i) =>
            pad([EMPTY, EMPTY, ...pad(l.slice(1), hw - 3), EMPTY, ...pad((facts[half + i] || []).slice(1), hw)], w),
          ),
        left = columns(
          cells.map((c) => c[0]),
          w - 1,
        ).flatMap((c) => narrow(c, w));
      rows = [...f.slice(0, cut_), pad([], w), ...view(left, room - cut_ - 1)];
      const t = left.findIndex((l) => used(l));
      if (t >= 0 && !view(left, room - cut_ - 1).includes(left[t])) rows[cut_] = left[t];
    }
  } else
    rows = view(
      columns(body, w - 1).flatMap((l) => narrow(l, w)),
      room,
    );
  if (rows.length + foot.length + 3 <= H && foot.length) rows = [...rows, pad([], w)];
  return [edge(all[0]), ...[...rows, ...foot].map((l) => [side, ...pad(l, w), side]), edge(all[all.length - 1])];
}
function layer(g, S, o) {
  const d = S.d;
  if (o.t === 'issue') issueCard(g, S, o);
  if (o.t === 'epic') epicCard(g, S, o);
  if (o.t === 'pr') prCard(g, S, o);
  if (o.t === 'edit') editor(g, S, o);
  if (o.t === 'talk')
    talk(
      g,
      S,
      o,
      S.ov.some((q) => q.t === 'edit'),
    );
  if (o.t === 'view') viewer(g, S, o);
  if (o.t === 'menu') {
    const w = Math.max(44, len(o.title) + 16, len(o.foot || '') + 6, ...o.opts.map((q) => len(q[1]) + len(q[2]) + 12)),
      [x, y] = popup(g, w, o.opts.length + (o.foot ? 6 : 4), o.title, 'q back');
    if (o.foot) g.put(x + 3, y + o.opts.length + 3, o.foot, g_);
    o.opts.forEach(([k, t, n, c], i) => {
      if (i === o.i) g.sel(x + 1, y + 2 + i, w - 2);
      g.seq(x + 3, y + 2 + i, [k + '  ', M, 1], [t, '', i === o.i]);
      if (n) g.right(x + w - 2, y + 2 + i, [n, c]);
    });
  }
  if (o.t === 'prompt' && o.find) {
    const r = found(S, o.text),
      [x, y] = popup(g, 84, 17, 'Find', `${r.length} found`, 5);
    g.seq(x + 3, y + 1, ['/ ', M, 1], [o.text, '', 1], ['█', M]);
    r.slice(0, 12).forEach(({ k, e, n, z, p, id, far }, i) => {
      const on = i === (o.i || 0),
        yy = y + 3 + i,
        it = n || (z && sentOf(d, z));
      if (far) {
        if (on) g.sel(x + 1, yy, 82);
        g.seq(x + 3, yy, [id, on ? '' : g_], '  ', [cut(far.title, 50), '', on]);
        g.right(x + 82, yy, [`${S.org.jira ? 'board' : 'team'} ${far.team}`, g_]);
        return;
      }
      if (k)
        return row(
          g,
          d,
          x + 1,
          yy,
          82,
          k,
          [...(d.items[k].parent ? [[`in ${d.items[k].parent}   `, g_]] : []), placeText(d, k)],
          on,
        );
      if (on) g.sel(x + 1, yy, 82);
      if (p) {
        g.seq(x + 3, yy, [I.pr, prState(p)[1]], ' ', [id, on ? '' : g_], '  ', [
          cut(p.title, 76 - len(id) - 16),
          '',
          on,
        ]);
        g.right(x + 82, yy, prState(p).slice(0, 2));
        return;
      }
      g.seq(
        x + 3,
        yy,
        e ? [I.epic, M] : [I[it.kind], KIND[it.kind]],
        ' ',
        ...(e ? [[e.n, '', on]] : [[id, on ? '' : g_], '  ', [cut(it.title, 50), '', on]]),
      );
      g.right(x + 82, yy, e ? [e.end ? 'finished epic' : 'epic', g_] : z ? [`sent to ${z.team}`, g_] : ['Inbox', Y]);
    });
    if (!r.length) g.put(x + 3, y + 3, 'Nothing matches.', g_);
    g.put(x + 3, y + 15, 'arrows move, enter opens, backspace on an empty line goes back', g_);
  }
  if (o.pick) {
    const l = pickHits(o),
      [x, y] = popup(g, Math.max(54, len(o.label) + 24), 18, o.label, 'backspace back', 5);
    g.seq(x + 3, y + 1, [o.text, '', 1], ['█', M], ...(o.text ? [] : [[' type to search', g_]]));
    const more = scroll(
      g,
      l.map((q, i) => [
        (yy) => {
          const on = i === (o.i || 0);
          if (on) g.sel(x + 1, yy, Math.max(54, len(o.label) + 24) - 2);
          g.put(x + 3, yy, q || 'Nobody yet', '', on);
        },
        i === (o.i || 0),
      ]),
      y + 3,
      12,
    );
    if (!l.length) g.put(x + 3, y + 3, 'Nothing matches.', g_);
    g.put(x + 3, y + 16, `arrows move, enter chooses${more > 0 ? `, ${more} more below` : ''}`, g_);
  }
  if (o.link) {
    const l = linkHits(S, o),
      p = d.prs.find(sameP(o.link)),
      i = o.i || 0,
      [x, y] = popup(g, 84, 20, o.label, 'backspace back', 5);
    if (!p) return;
    g.put(x + 3, y + 1, cut(p.title, 60), '', 1);
    g.right(x + 82, y + 1, [`by ${prBy(d, p)}`, g_]);
    g.seq(x + 3, y + 3, ['Item  ', g_], [o.text, '', 1], ['█', M], ...(o.text ? [] : [[' type to search', g_]]));
    l.forEach((q, j) => {
      const yy = y + 5 + j + (q.k ? 0 : 1);
      if (q.k)
        return row(
          g,
          d,
          x + 1,
          yy,
          82,
          q.k,
          [...(d.items[q.k].parent ? [[`in ${d.items[q.k].parent}   `, g_]] : []), placeText(d, q.k)],
          i === j,
        );
      if (i === j) g.sel(x + 1, yy, 82);
      g.put(x + 3, yy, q.make ? 'Make a new task from this pull request' : `Unlink it from ${p.item}`, '', i === j);
    });
    g.put(x + 3, y + 18, 'It links itself when the branch or title has an item number in it.', g_);
  }
  if (o.repo) {
    const l = repoHits(S, o),
      i = o.i || 0,
      [x, y] = popup(g, 84, 22, `Branch for ${o.repo}`, 'backspace back', 5),
      lines = [];
    g.seq(x + 3, y + 1, ['Repository  ', g_], [o.text, '', 1], ['█', M], ...(o.text ? [] : [[' type to search', g_]]));
    l.forEach((q, j) => {
      if (!j || l[j - 1].g !== q.g) {
        if (j) lines.push([null]);
        lines.push([
          (yy) =>
            g.put(
              x + 3,
              yy,
              {
                mine: `Branches of ${o.repo}`,
                team: tm(d).everyone ? 'New branch in' : `New branch, team ${d.team}`,
                loose: 'Branches without an item',
                rest: 'New branch, others you can push to',
              }[q.g],
              q.g === 'rest' ? g_ : '',
              1,
            ),
        ]);
      }
      lines.push([
        (yy) => {
          if (j === i) g.sel(x + 1, yy, 82);
          g.seq(x + 3, yy, [I.repo + ' ', g_], [q.n, '', j === i]);
          g.right(x + 82, yy, [cut(q.why, 56), q.b ? '' : g_]);
        },
        j === i,
      ]);
    });
    if (!l.length) g.put(x + 3, y + 3, 'No repository you can push to matches that.', g_);
    const more = scroll(g, lines, y + 3, 14);
    if (more > 0) g.right(x + 82, y + 17, [`${more} more`, g_]);
    g.line(x + 1, y + 18, 82);
    g.put(x + 3, y + 19, `A branch made elsewhere links itself when its name has ${o.repo} in it.`, g_);
    g.put(
      x + 3,
      y + 20,
      { mine: 'arrows move, enter renames or unlinks it', loose: 'arrows move, enter links this branch' }[
        (l[i] || {}).g
      ] || 'arrows move, enter creates the branch and links it',
      g_,
    );
  }
  if (o.t === 'setup') {
    const [x, y] = popup(g, 82, 19, 'Set up a new server', 'q back', 6),
      line = (i, yy, t, st, c, more) => {
        if (o.i === i) g.sel(x + 1, yy, 80);
        g.put(x + 3, yy, t, '', o.i === i);
        g.right(x + 80, yy, [st, c]);
        g.put(x + 3, yy + 1, more, g_);
      };
    if (!o.code) {
      g.put(x + 3, y + 2, `Nobody has signed in to ${HOME} yet`, '', 1);
      g.put(x + 3, y + 4, 'When it started, the server printed a code. Whoever has it becomes the', g_);
      g.put(x + 3, y + 5, 'first admin, so nobody else can take the server over.', g_);
      g.put(x + 3, y + 7, '$ docker compose logs lazyagile', g_);
      g.seq(x + 3, y + 8, ['Lazyagile is ready. Setup code: '], [CODE, Y, 1]);
      line(0, y + 11, 'Type the code', 'enter', M, '');
    } else {
      g.put(x + 3, y + 2, 'How do people sign in? Choose one, or both.', '', 1);
      line(
        0,
        y + 4,
        '§GitHub, GitLab or Forgejo',
        o.gh ? `${o.gh === 'GitHub' ? '§GitHub' : o.gh} connected` : 'not connected',
        o.gh ? G : g_,
        'Brings your teams and repositories, and moves items when work merges.',
      );
      line(
        1,
        y + 7,
        'Single sign-on',
        o.sso ? cut(o.sso, 40) : 'not set',
        o.sso ? G : g_,
        'For people without an account there. Works with Entra, Okta, Google, more.',
      );
      line(2, y + 10, 'Finish', o.gh || o.sso ? 'ready' : '', G, `Everyone else then runs lazyagile login ${HOME}`);
      g.line(x + 1, y + 13, 80);
      g.put(x + 3, y + 14, 'Your sign-in service asks for a return address. It is', g_);
      g.put(x + 3, y + 15, `https://${HOME}/login/done`, '');
    }
    hints(g, y + 17, 'j/k move, enter choose', x + 3);
  }
  if (o.t === 'shell') {
    const [x, y] = popup(g, 88, 14, 'In your terminal, outside the app', 'q back', 7),
      n = needsOf(d).length,
      k = 'LA-142',
      it = d.items[k];
    g.seq(x + 3, y + 2, ['~/code/server $ ', g_], 'lazyagile status');
    g.seq(
      x + 3,
      y + 3,
      [tm(d).everyone ? 'acme' : `acme / ${d.team}`, M],
      '   ',
      ...(it && placeOf(d, k)
        ? [[k, '', 1], ` ${cut(it.title, 28)}, `, [placeText(d, k)[0].toLowerCase(), placeText(d, k)[1]], '  ']
        : []),
      [I.bell + ' ', Y],
      [`${n} ${n === 1 ? 'needs' : 'need'} you`, Y],
    );
    g.put(x + 3, y + 6, 'With --short it fits in your shell prompt or tmux bar:', g_);
    g.seq(
      x + 3,
      y + 8,
      ['~/code/server ', B],
      ['feat/142-accept-invite ', M],
      ...(it && placeOf(d, k) ? [[k + ' ', '']] : []),
      [`${I.bell} ${n} `, Y],
      ['$ ', G],
      ['█', g_],
    );
    g.put(x + 3, y + 11, 'It takes the item from the branch you are on.', g_);
  }
  if (o.t === 'hello') {
    const [x, y] = popup(g, 82, 21, 'Welcome to Lazyagile', o.out && !o.step ? '' : 'q back', 6),
      own = o.step === 'own',
      TEXT = {
        jira: ['Jira', 'You see and change what is in Jira. Nothing to install or host.'],
        own: ['Your own server', `Everything is kept on ${HOME}, which acme runs itself.`],
        GitHub: ['§GitHub', own ? 'Your teams and their repositories come along.' : ''],
        GitLab: ['GitLab', own ? 'Your groups and their projects come along.' : ''],
        Forgejo: ['Forgejo', own ? 'Your teams and their repositories come along.' : ''],
        sso: ['Single sign-on', 'The same login you use for everything else at acme.'],
        git: ['Connect §GitHub, GitLab or Forgejo', 'You need it to make branches and to approve pull requests.'],
        later: ['Later', 'b on an item asks again.'],
      };
    g.put(
      x + 3,
      y + 2,
      o.sso
        ? 'You are signed in through acme. Connect your code too?'
        : own
          ? `Sign in to ${HOME}`
          : o.step === 'code'
            ? 'Where is your code?'
            : 'Where does your team keep its work?',
      '',
      1,
    );
    g.put(
      x + 3,
      y + 3,
      o.sso
        ? ''
        : own
          ? 'Your browser opens and you log in there, so your password stays there.'
          : o.step === 'code'
            ? 'Branches, pull requests and the Dev tab come from there.'
            : 'You can change this later.',
      g_,
    );
    helloRows(o).forEach((k, i) => {
      const yy = y + 5 + i * 3,
        [t, more] = TEXT[k];
      if (o.i === i) g.sel(x + 1, yy, 80);
      g.put(x + 3, yy, t, '', o.i === i);
      g.put(x + 3, yy + 1, more, g_);
    });
    if (own && !o.sso)
      g.seq(
        x + 3,
        y + 17,
        ['Only in this prototype:  ', g_],
        ['n', M, 1],
        [' no teams there yet   ', g_],
        ['f', M, 1],
        [' first one on a new server', g_],
      );
    if (o.sso)
      g.seq(x + 3, y + 17, ['Only in this prototype:  ', g_], ['n', M, 1], [' nobody put you in a team yet', g_]);
    hints(g, y + 19, 'j/k move, enter choose', x + 3);
  }
  if (o.t === 'time') {
    const it = d.items[o.k],
      l = it.log || [],
      h = Math.max(1, Math.min(l.length, 14)),
      [x, y] = popup(g, 80, h + 11, `Time on ${o.k}`, 'q back'),
      sub = subTime(d, o.k),
      by = {},
      i = Math.min(o.i, l.length - 1);
    g.put(x + 3, y + 1, cut(it.title, 72), g_);
    for (const q of l) by[q.who] = (by[q.who] || 0) + q.m;
    if (!l.length) g.put(x + 3, y + 3, 'Nobody has logged time on it yet.', g_);
    scroll(
      g,
      l.map((q, j) => [
        (yy) => {
          const on = j === i;
          if (on) g.sel(x + 1, yy, 78);
          g.put(x + 3, yy, q.day === d.today ? 'today' : dstr(q.day), g_);
          g.put(x + 13, yy, q.who, '', on);
          g.right(x + 32, yy, [took(q.m), '', 1]);
          g.put(x + 35, yy, cut(q.note, 42), g_);
        },
        j === i,
      ]),
      y + 3,
      h,
    );
    g.line(x + 1, y + 4 + h, 78);
    g.seq(
      x + 3,
      y + 5 + h,
      ['Together  ', g_],
      [took(logged(d, o.k)), '', 1],
      [
        Object.keys(by).length > 1
          ? `   ${cut(
              Object.entries(by)
                .map(([n, m]) => `${n} ${took(m)}`)
                .join(', '),
              50,
            )}`
          : '',
        g_,
      ],
    );
    if (sub) g.seq(x + 3, y + 6 + h, ['Subtasks  ', g_], took(sub));
    g.put(
      x + 3,
      y + 7 + h,
      timed(S, o.k)
        ? `Your timer runs on it, ${took(ran(S))} so far.`
        : d.org.jira
          ? 'This is the work log of the item in Jira.'
          : 'Everyone in the team can see this.',
      timed(S, o.k) ? G : g_,
    );
    hints(
      g,
      y + 9 + h,
      `a add, ${l.length ? 'enter change, x delete, ' : ''}T ${timed(S, o.k) ? 'stop' : 'start'} the timer, u undo`,
      x + 3,
    );
  }
  if (o.t === 'none') {
    const [x, y] = popup(g, 82, 14, 'Welcome to Lazyagile', '', 8);
    g.put(x + 3, y + 2, 'You are signed in, but nobody has put you in a team yet.', '', 1);
    g.seq(
      x + 3,
      y + 4,
      ['Ask an admin at acme to add you: ', g_],
      S.org.boss.filter((n) => n !== 'you').join(' or ') || 'your own',
      ['.', g_],
    );
    g.put(x + 3, y + 5, 'They see your name under Needs you already.', g_);
    g.put(x + 3, y + 7, 'Lazyagile opens your team by itself as soon as you are in one.', g_);
    g.seq(x + 3, y + 9, ['Only in this prototype:  ', g_], ['enter', M, 1], [' an admin adds you', g_]);
    hints(g, y + 12, 'x sign out', x + 3);
  }
  if (o.t === 'folk') {
    const org = d.org,
      l = folkOf(org),
      h = Math.min(l.length, 15),
      [x, y] = popup(g, 92, h + 11, 'Everyone on this server', 'q back'),
      n = l[Math.min(o.i, l.length - 1)];
    g.put(x + 3, y + 2, 'Name', g_);
    g.put(x + 18, y + 2, 'Teams', g_);
    g.right(x + 74, y + 2, ['Last here', g_]);
    scroll(
      g,
      l.map((q, i) => [
        (yy) => {
          const on = i === o.i,
            out = org.out.includes(q),
            ts = teamsWith(S, q);
          if (on) g.sel(x + 1, yy, 90);
          g.put(x + 3, yy, q, out ? g_ : '', on);
          g.put(
            x + 18,
            yy,
            out ? 'removed' : ts.length ? cut(ts.join(', '), 40) : 'in no team',
            out ? g_ : ts.length ? '' : Y,
          );
          g.right(x + 74, yy, [out ? '' : LAST[q] || 'today', g_]);
          if (org.boss.includes(q)) g.right(x + 90, yy, ['server admin', M]);
        },
        i === o.i,
      ]),
      y + 3,
      h,
    );
    g.line(x + 1, y + 4 + h, 90);
    g.put(x + 3, y + 5 + h, 'A server admin looks after everything in acme: teams, people and how you sign in.', g_);
    g.put(
      x + 3,
      y + 6 + h,
      org.sso
        ? 'Whoever signs in through acme shows up here. Remove someone, and they are kept out.'
        : 'Whoever signs in with GitHub shows up here. Remove someone, and they are kept out.',
      g_,
    );
    hints(
      g,
      y + 9 + h,
      `j/k move, ${org.out.includes(n) ? 'x let them back in' : `${org.sso ? 'w put in a team, ' : ''}enter server admin, x remove`}`,
      x + 3,
    );
  }
  if (o.t === 'teams') {
    const l = myTeams(S),
      h = Math.min(l.length, 6) * 2,
      [x, y] = popup(
        g,
        78,
        13 + h,
        d.org.jira
          ? o.first
            ? 'Which board do you want to open?'
            : 'Switch board'
          : o.first
            ? 'Which team do you want to open?'
            : 'Switch team',
        'q back',
      ),
      lines = [];
    g.seq(
      x + 3,
      y + 2,
      ...(d.org.jira || d.org.sso ? [] : [[I.github + ' ', g_]]),
      ['acme', '', 1],
      [
        d.org.plain
          ? '   has no GitHub teams'
          : d.org.jira
            ? `   you use ${l.length} of its ${shown(d.org).length} boards in Jira`
            : shown(d.org).length === 1
              ? '   you are in its only team'
              : `   you are in ${l.length} of its ${shown(d.org).length} teams`,
        g_,
      ],
    );
    l.forEach((t, i) => {
      const on = i === o.i,
        T = teamOf(d.org, t),
        q = t === d.team ? d : (S.teams[t] || {}).d;
      if (i) lines.push([null]);
      lines.push([
        (yy) => {
          if (on) g.sel(x + 1, yy, 76);
          g.seq(
            x + 3,
            yy,
            [`${i + 1}  `, M, 1],
            [t.padEnd(16), '', on],
            [
              `${T.people.length === 1 ? 'only you' : `${T.people.length} people`}, ${d.org.jira ? `${JCOLS.length} columns, ${q && flowing(q) ? 'no sprints' : 'sprints'}` : T.repos.length ? `${T.repos.length} repositories` : 'single sign-on'}`,
              g_,
            ],
          );
          if (t === d.team && !o.first) g.right(x + 76, yy, ['open now', G]);
          else {
            const w = waitIn(S, t);
            if (w || (q && q.news.length))
              g.right(
                x + 76,
                yy,
                [w ? `${w} waiting for you` : '', Y],
                [q && q.news.length ? `${w ? ', ' : ''}${q.news.length} in the Inbox` : '', g_],
              );
          }
        },
        on,
      ]);
    });
    scroll(g, lines, y + 4, h);
    g.line(x + 1, y + 5 + h, 76);
    g.put(
      x + 3,
      y + 6 + h,
      d.org.jira
        ? 'A board is your team here. Its columns, sprints and points come along.'
        : 'Lazyagile opens this team from now on, until you choose another.',
      g_,
    );
    g.put(x + 3, y + 7 + h, 'S does that in the app, or lazyagile teamselect in your terminal.', g_);
    hints(
      g,
      y + 11 + h,
      `j/k move, enter open, ${d.org.sso ? 'a new team, ' : ''}e every ${d.org.jira ? 'board' : 'team'} in acme`,
      x + 3,
    );
    if (d.org.hidden.length)
      g.put(x + 3, y + 8 + h, cut(`Hidden by ${d.org.jira ? 'you' : 'an admin'}: ${d.org.hidden.join(', ')}`, 72), g_);
  }
  if (o.t === 'admin') {
    const org = d.org,
      l = allTeams(org),
      h = Math.min(l.length, 15),
      [x, y] = popup(g, 92, h + 11, org.jira ? 'Boards in acme' : 'Teams in acme', 'q back'),
      lines = l.map((t, i) => [
        (yy) => {
          const on = i === o.i,
            hid = org.hidden.includes(t),
            m = org.made.find((q) => q.n === t),
            [a, b] = sizeOf(org, t);
          if (on) g.sel(x + 1, yy, 90);
          g.put(x + 3, yy, t, hid ? g_ : '', on);
          g.put(x + 20, yy, m ? (m.group ? 'a group' : 'made by hand') : org.plain ? 'everyone' : from_(org), g_);
          g.right(x + 45, yy, [String(a), hid ? g_ : '']);
          if (!org.jira) g.right(x + 62, yy, [m ? '·' : String(b), hid || m ? g_ : b ? '' : Y]);
          g.right(
            x + 90,
            yy,
            hid
              ? ['hidden', Y]
              : t === d.team
                ? ['open now', G]
                : yours(org).includes(t)
                  ? ['you are in it', g_]
                  : ['', ''],
          );
        },
        i === o.i,
      ]);
    g.put(x + 3, y + 2, org.jira ? 'Board' : 'Team', g_);
    g.put(x + 20, y + 2, 'From', g_);
    g.right(x + 45, y + 2, ['People', g_]);
    if (!org.jira) g.right(x + 62, y + 2, ['Repositories', g_]);
    scroll(g, lines, y + 3, h);
    g.line(x + 1, y + 4 + h, 90);
    if (org.jira) {
      g.put(x + 3, y + 5 + h, 'On Jira a board is your team. Who works on it comes from there too.', g_);
      g.put(x + 3, y + 6 + h, 'Hiding a board only hides it for you.', g_);
    } else if (org.sso) {
      g.put(x + 3, y + 5 + h, 'Single sign-on brings people, but no teams. So you make them here, by hand or', g_);
      g.put(x + 3, y + 6 + h, 'from a group. Only admins of acme see this list.', g_);
    } else
      g.seq(
        x + 3,
        y + 5 + h,
        ['A team has the repositories where GitHub gives it ', g_],
        roleName(org),
        ['.   ', g_],
        [',', M, 1],
        [' changes it', g_],
      );
    if (!org.jira && !org.sso)
      g.put(x + 3, y + 6 + h, 'Hiding a team here changes nothing on GitHub. Only admins of acme see this list.', g_);
    const t = l[o.i],
      m = org.made.some((q) => q.n === t);
    hints(
      g,
      y + 9 + h,
      `j/k move, ${yours(org).includes(t) ? 'enter open, ' : ''}x ${m ? 'hide or delete' : org.hidden.includes(t) ? 'show again' : 'hide'}, ${m ? 'w people, r rename, ' : ''}${org.sso ? 'a new team, ' : ''}${org.jira ? 'q back' : 'p everyone'}`,
      x + 3,
    );
  }
  if (o.t === 'crew') {
    const m = d.org.made.find((t) => t.n === o.team),
      l = crewOf(S),
      h = Math.min(l.length, 14),
      [x, y] = popup(g, 66, h + 9, `Who is in ${o.team}`, 'q done');
    g.seq(x + 3, y + 2, [I.boxed + ' ', G], 'you');
    scroll(
      g,
      l.map((n, i) => [
        (yy) => {
          const on = i === o.i,
            has = m.people.includes(n);
          if (on) g.sel(x + 1, yy, 64);
          g.seq(x + 3, yy, [(has ? I.boxed : I.box) + ' ', has ? G : g_], [n, has ? '' : g_, on]);
          g.right(x + 64, yy, has ? ['in the team', g_] : ['', '']);
        },
        i === o.i,
      ]),
      y + 3,
      h,
    );
    g.put(x + 3, y + h + 4, 'Everyone at acme who has signed in once is on this list.', g_);
    hints(g, y + h + 6, 'j/k move, space in or out', x + 3);
  }
  if (o.block) {
    const { ks, i } = blockPick(S, o),
      [x, y] = popup(g, 84, 18, o.label, 'backspace back', 5);
    const of_ = d.org.jira ? 'board.' : 'team.';
    g.put(
      x + 3,
      y + 1,
      o.rel
        ? `Type a number or some words. It can be an item of another ${of_}`
        : `Write the reason, or pick the item it waits for, also one of another ${of_}`,
      g_,
    );
    if (i === 0 && !o.rel) g.sel(x + 1, y + 3, 82);
    g.seq(
      x + 3,
      y + 3,
      [o.rel ? 'Item  ' : 'Reason  ', g_],
      ...(o.text ? [[o.text, '', 1]] : []),
      ['█', M],
      ...(o.text || o.rel ? [] : [[' you can leave it empty', g_]]),
    );
    ks.forEach((k, j) => {
      if (!k.id)
        return row(
          g,
          d,
          x + 1,
          y + 5 + j,
          82,
          k,
          [
            ...(d.items[k].parent ? [[`in ${d.items[k].parent}   `, g_]] : []),
            placeOf(d, k) ? place(d, spot(d, k)) : ['Closed', g_],
          ],
          i === j + 1,
        );
      if (i === j + 1) g.sel(x + 1, y + 5 + j, 82);
      g.seq(x + 3, y + 5 + j, [I.user, g_], ' ', [k.id, g_], '  ', [cut(k.title, 50), '', i === j + 1]);
      g.right(x + 82, y + 5 + j, [`${d.org.jira ? 'board' : 'team'} ${k.team}`, C]);
    });
    if (!ks.length) g.put(x + 3, y + 5, o.rel ? 'No item matches.' : 'No item matches, so this is the reason.', g_);
    g.put(
      x + 3,
      y + 16,
      o.rel ? 'arrows pick an item, enter links it' : 'arrows pick an item, enter marks it as blocked',
      g_,
    );
  }
  if (o.t === 'help') {
    const J = d.org.jira,
      all = [],
      col = (cx, rows) => all.push(...rows, _),
      _ = [''],
      W = g.real.w,
      H = g.real.h;
    col(3, [
      ['Move around'],
      ['1 to 6', 'go to a tab'],
      ['j k', 'down, up'],
      ['h l', 'panel, column or view'],
      ['gg G', 'first, last'],
      ['enter', 'open'],
      ['q', 'back, or show everything'],
      ['S', J ? 'switch board' : 'switch team'],
      [',', 'settings, people, sign out'],
      _,
      ['Find'],
      ['/', 'find anything, also PRs'],
      ['f z', 'filter, hide subtasks'],
      ['C', 'closed items, finished epics'],
      [':', 'command, or an item number'],
      ['y Y', 'copy number, with its title'],
      ['u U', 'undo, redo'],
      [':q', 'leave Lazyagile'],
      _,
      ['Sprints, on Backlog'],
      ['s', 'the list: plan, start'],
      ['t r', 'there: dates, goal'],
      ['x', 'there: complete or delete'],
    ]);
    col(41, [
      ['Change an item'],
      ['a A', 'add, add a subtask'],
      ['r', 'rename'],
      ['d o', 'description, open its links'],
      ['c', 'comments, @ tells someone'],
      ['w', 'who has it'],
      ['p e', 'points, epic'],
      ['t i', 'type, priority'],
      ['D F', 'due date, follow'],
      ['b', 'branch: new, link, rename'],
      ['B', 'link: blocked by, relates to'],
      ['T W', 'timer, time spent'],
      ['h', 'on a card: its history'],
      ['x', J ? 'close' : 'close, or deny in the Inbox'],
      _,
      ['Carry it'],
      ['H L', 'to the side'],
      ['J K', 'down, up'],
      ['m', J ? 'to a status or sprint' : 'to a status, sprint or team'],
      _,
      ['Several at once'],
      ['v', 'select, then the next one'],
      ['m w p e', 'and i D F x H L change them'],
      ['q', 'let go of them'],
    ]);
    col(79, [
      ['Epics'],
      ['t w', 'dates, owner'],
      ['x', 'complete or delete'],
      _,
      ['Pull requests, on Dev'],
      ['enter', 'open the pull request'],
      ['A R', 'approve, ask for changes'],
      ['M', 'merge'],
      ['w n', 'choose a reviewer, nudge'],
      ['e', 'the item it belongs to'],
      ['c', 'comments, on GitHub'],
      ['b o', 'check out, open in browser'],
      _,
      ['Vulnerabilities, on Dev'],
      ['M', 'merge the fixes that pass'],
      ['a w', 'add an item, who fixes it'],
      ['x', 'accept the risk'],
      ['C', 'accepted risks'],
    ]);
    const n = W >= 120 ? 3 : W >= 80 ? 2 : 1,
      cw = 38,
      sets = all.reduce((l, q) => (q === _ ? l.push([]) : l[l.length - 1].push(q), l), [[]]).filter((q) => q.length),
      cols = Array.from({ length: n }, () => []),
      tall = Math.ceil(all.length / n) + 1; // sections stay whole
    let c = 0;
    sets.forEach((q, i) => {
      if (n === 3) c = i < 3 ? 0 : i < 6 ? 1 : 2;
      else if (c < n - 1 && cols[c].length + q.length / 2 > tall) c++;
      if (cols[c].length) cols[c].push(_);
      cols[c].push(...q);
    });
    const most = Math.max(...cols.map((q) => q.length)),
      h = Math.min(most, H - 9),
      off = (o.i = Math.max(0, Math.min(o.i || 0, most - h))),
      pw = n === 3 ? 118 : n * cw + 3,
      [x, y] = popup(g, pw, h + 7, 'All keys', h < most ? 'j/k scroll, q back' : 'q back', 2);
    cols.forEach((q, i) =>
      q
        .slice(off, off + h)
        .forEach(([k, t], j) =>
          t
            ? g.seq(x + 3 + cw * i, y + 2 + j, [k.padEnd(9), M, 1], cut(t, cw - 10))
            : g.put(x + 3 + cw * i, y + 2 + j, k, '', 1),
        ),
    );
    if (off + h < most) g.right(x + pw - 2, y + h + 6, [` ${most - off - h} more `, g_]);
    wrap('h j k l move you. H J K L take the item with you.', pw - 6)
      .slice(0, 1)
      .forEach((q) => g.put(x + 3, y + h + 3, q, Y));
    g.put(
      x + 3,
      y + h + 4,
      cut(
        'Only here:  :jira  :own  :welcome  :setup  :notify  :overnight  :away  :status  :offline  :online  :reset',
        pw - 5,
      ),
      g_,
    );
  }
  if (o.t === 'closed') {
    const l = closedList(d, o.kind),
      h = Math.max(1, Math.min(l.length, 14)),
      [x, y] = popup(
        g,
        92,
        h + 10,
        { items: 'Closed items', epics: 'Finished epics', risks: 'Accepted risks' }[o.kind],
        'q back',
      ),
      c = l[o.i],
      who = (q) => (q === 'you' ? 'You' : q);
    if (!l.length)
      g.put(
        x + 3,
        y + 2,
        {
          items: 'Nothing is closed. x closes an item.',
          epics: 'No epic is finished yet. x on an epic completes it.',
          risks: 'No risk is accepted.',
        }[o.kind],
        g_,
      );
    scroll(
      g,
      l.map((q, i) => [
        (yy) => {
          const on = i === o.i,
            it = q.k ? d.items[q.k] : q.n;
          if (on) g.sel(x + 1, yy, 90);
          if (o.kind === 'epics') {
            const z = epic(d, q);
            g.seq(x + 3, yy, [I.epic, M], '  ', [q.n, '', on]);
            g.put(x + 42, yy, `${z.done} of ${z.total} done`, g_);
            g.right(x + 90, yy, [`finished ${dstr(q.end)}`, g_]);
          } else if (o.kind === 'risks') {
            g.seq(x + 3, yy, [I.shield, SEV[q.v.sev]], '  ', [q.v.name.padEnd(16), '', on], [q.v.why, g_]);
            g.right(x + 90, yy, [`${q.who}, ${ago(q.t)}`, g_]);
          } else {
            g.seq(
              x + 3,
              yy,
              [I[it.kind], KIND[it.kind]],
              ' ',
              [(q.k || it.id).padEnd(8), g_],
              [cut(it.title, 46), '', on],
            );
            g.right(x + 90, yy, [`${q.who}, ${ago(q.t)}`, g_]);
          }
        },
        i === o.i,
      ]),
      y + 2,
      h,
    );
    g.line(x + 1, y + 3 + h, 90);
    if (c) {
      const t =
        o.kind === 'epics'
          ? `${dstr(c.start)} to ${dstr(c.end)}${c.who ? `, owned by ${c.who}` : ''}`
          : o.kind === 'risks'
            ? `Reason: ${c.why}`
            : c.why
              ? `Reason: ${c.why}`
              : c.n
                ? 'Closed on GitHub too'
                : `Was in ${toText(d, lists(d).includes(c.was) ? c.was : 'backlog')}`;
      g.put(x + 3, y + 4 + h, cut(t, 86));
      g.put(
        x + 3,
        y + 5 + h,
        o.kind === 'risks'
          ? `${plural(c.v.repos.length, 'repository').replace('ys', 'ies')}: ${cut(c.v.repos.join(', '), 60)}`
          : o.kind === 'items'
            ? 'Find lists closed items too.'
            : '',
        g_,
      );
    }
    hints(
      g,
      y + 8 + h,
      c
        ? `j/k move, ${o.kind === 'risks' ? '' : 'enter open, '}x ${o.kind === 'risks' ? 'put it back on the list' : 'reopen'}, u undo`
        : 'q back',
      x + 3,
    );
  }
  if (o.t === 'bots') {
    const l = d.bots,
      h = Math.max(1, Math.min(l.length, 14)),
      [x, y] = popup(g, 92, h + 7, 'Updates from bots', 'q back'),
      ok = l.filter((q) => q.st === 'ok').length;
    if (!l.length) g.put(x + 3, y + 2, 'No updates are waiting.', g_);
    scroll(
      g,
      l.map((q, i) => [
        (yy) => {
          const on = i === o.i;
          if (on) g.sel(x + 1, yy, 90);
          g.put(x + 3, yy, prName(q), g_);
          g.put(x + 19, yy, q.title, '', on);
          g.right(
            x + 90,
            yy,
            ...{
              ok: [[I.ok + ' ', G], 'passed'],
              fail: [
                [I.fail + ' ', R],
                ['failed', R],
              ],
              running: [
                [I.running + ' ', Y],
                ['running', Y],
              ],
            }[q.st],
            [q.age.padStart(5), g_],
          );
        },
        i === o.i,
      ]),
      y + 2,
      h,
    );
    hints(
      g,
      y + 5 + h,
      l.length ? `j/k move, M merge, A merge all ${ok} that passed, o browser, u undo` : 'u undo',
      x + 3,
    );
  }
  if (o.t === 'settings') {
    const l = rowsOf(S),
      W = Math.min(92, g.real.w - 2),
      V = W < 92 ? W >> 1 : 45,
      [x, y] = popup(g, W, l.length + 12, `Settings of ${d.team}`, 'q back'),
      ad = d.org.jira || roleOf(d, 'you') === 'admin';
    l.forEach(([id, a, b], i) => {
      const yy = y + 2 + i;
      if (i === o.i) g.sel(x + 1, yy, W - 2);
      g.put(x + 3, yy, cut(a, V - 4), '', i === o.i);
      g.put(x + V, yy, cut(b, W - V - 3), !ad ? g_ : '');
    });
    const [id] = l[Math.min(o.i, l.length - 1)],
      own =
        'Saved on the board in Jira, so everyone sees the same. Without the right to change the board there, your change is only for you.',
      t =
        {
          me: 'Signing out here, or signing in as someone else, changes nothing for the team.',
          site: 'An item you change in Lazyagile changes in Jira, and the other way around. There is no server in between.',
          cols: `${JCOLS.map((q) => q[1]).join(', ')}. The board scrolls sideways when they don't fit.`,
          tell: 'Shown by your own computer while Lazyagile is open, also when it runs on a server over SSH if your terminal supports it. Everyone sets this for themselves.',
          flow: 'Without sprints you take work from the backlog whenever there is room. Points and epics work the same.',
          caps: `The number above a column turns red when there is more in it. Subtasks don't count.${d.org.jira ? ' These limits come from the board in Jira.' : ''}`,
          weeks: 'Sprints you plan from now on get this length. s and t changes one sprint.',
          points: `What p offers on an item.${d.org.jira ? ` ${own}` : ''}`,
          people: d.org.jira ? 'Who has work on this board.' : 'Who is in the team, and what each of them may do.',
        }[id] ||
        (d.org.jira
          ? `Counted from the day it was found. ${own}`
          : 'Counted from the day it was found. Changing it moves the deadlines of open ones.');
    g.line(x + 1, y + 3 + l.length, W - 2);
    wrap(t, W - 8)
      .slice(0, 4)
      .forEach((q, i) => g.put(x + 3, y + 4 + l.length + i, q, g_));
    if (!ad)
      g.put(
        x + 3,
        y + 8 + l.length,
        cut(`You can look, but only admins change these: ${admins(d).join(' and ')}.`, W - 6),
        Y,
      );
    hints(g, y + 10 + l.length, `j/k move, enter ${ad ? 'change' : 'open people'}, u undo`, x + 3);
  }
  if (o.t === 'people') {
    const l = tm(d).people,
      h = Math.min(l.length, 14),
      [x, y] = popup(g, 80, h + 12, `People in ${d.team}`, 'q back'),
      n = l[Math.min(o.i, l.length - 1)],
      T = tm(d);
    scroll(
      g,
      l.map((q, i) => [
        (yy) => {
          const on = i === o.i,
            has = Object.keys(d.items).filter((k) => d.items[k].who === q && placeOf(d, k) && !isDone(d, k)).length,
            r = roleOf(d, q);
          if (on) g.sel(x + 1, yy, 78);
          g.seq(x + 3, yy, [I.user + ' ', g_], [q, '', on]);
          if (!d.org.jira) g.put(x + 28, yy, ROLES[r][0], r === 'admin' ? M : r === 'reader' ? g_ : '');
          g.right(x + 78, yy, [has ? plural(has, 'open item') : 'no open items', g_]);
        },
        i === o.i,
      ]),
      y + 2,
      h,
    );
    g.line(x + 1, y + 3 + h, 78);
    if (d.org.jira)
      [
        'Everyone who has work on this board. An admin of Jira adds people.',
        'What each of them may do is decided there too, and Lazyagile follows it.',
      ].forEach((q, i) => g.put(x + 3, y + 4 + h + i, q, g_));
    else
      Object.values(ROLES).forEach(([a, b], i) =>
        g.seq(
          x + 3,
          y + 4 + h + i,
          [a.padEnd(8), roleOf(d, n) === Object.keys(ROLES)[i] ? '' : g_, roleOf(d, n) === Object.keys(ROLES)[i]],
          [b, g_],
        ),
      );
    g.put(
      x + 3,
      y + 8 + h,
      d.org.jira
        ? ''
        : T.made
          ? 'You sign in through acme here. a adds or removes people.'
          : T.everyone
            ? 'Everyone in acme on GitHub is here.'
            : d.org.git === 'Forgejo'
              ? 'People come from Forgejo. Owners of acme there start as admins.'
              : 'People come from GitHub. Maintainers of the GitHub team start as admins.',
      g_,
    );
    hints(
      g,
      y + 10 + h,
      `j/k move, ${d.org.jira ? '' : roleOf(d, 'you') === 'admin' ? 'enter role, ' : ''}${d.org.jira ? '' : T.made ? 'a add or remove, ' : 'T plays someone leaving, '}u undo`,
      x + 3,
    );
  }
  if (o.t === 'hist') {
    const [x, y] = popup(g, 88, 28, `History of ${o.k}`, 'q back', 3),
      l = histAll(d, o.k);
    g.put(x + 3, y + 1, cut(d.items[o.k].title, 80), g_);
    scroll(
      g,
      l.flatMap(([who, what, why, a], i) => {
        const on = i === o.i,
          w = wrap(why || '', 78);
        return [
          [
            (yy) => {
              if (on) g.sel(x + 1, yy, 86);
              g.seq(x + 3, yy, [who === 'you' ? 'You' : who, '', 1], ` ${cut(what, 60)}`);
              g.right(x + 85, yy, [ago(a), g_]);
            },
            on,
          ],
          ...w.slice(0, 3).map((t) => [
            (yy) => {
              if (on) g.sel(x + 1, yy, 86);
              g.put(x + 5, yy, t, g_);
            },
          ]),
        ];
      }),
      y + 3,
      21,
    );
    hints(g, y + 26, 'j/k move, q back', x + 3);
  }
  if (o.t === 'past') {
    const p = d.past.find((q) => q.no === o.no),
      l = p.items || [],
      [x, y] = popup(g, 92, 28, `Sprint ${p.no}`, 'q back', 3);
    g.seq(x + 3, y + 2, [cut(p.goal || 'no goal', 60), '', 1]);
    g.seq(
      x + 3,
      y + 3,
      [`${span({ start: p.start, end: pastEnd(p) })}, `, g_],
      [`${p.done} of ${p.total} points done`, ''],
      p.mid && p.mid[0] ? [`. ${midText(...p.mid)}`, g_] : '',
    );
    const lines = [];
    [
      [1, 'Done', G],
      [0, 'Not finished', Y],
    ].forEach(([v, t, c]) => {
      if (!l.some((q) => q.done === v)) return;
      if (lines.length) lines.push([null]);
      lines.push([(yy) => g.put(x + 3, yy, t, c, 1)]);
      l.forEach((q, i) => {
        if (q.done === v)
          lines.push([
            (yy) => {
              const on = i === o.i;
              if (on) g.sel(x + 1, yy, 90);
              g.seq(x + 3, yy, [q.k.padEnd(9), g_], [cut(q.title, 64), '', on]);
              g.right(x + 90, yy, q.pts == null ? '–' : String(q.pts));
            },
            i === o.i,
          ]);
      });
    });
    if (!l.length) g.put(x + 3, y + 5, 'There was nothing in it.', g_);
    scroll(g, lines, y + 5, 19);
    hints(g, y + 26, 'j/k move, enter open', x + 3);
  }
  if (o.t === 'sprints') {
    const l = sprintRows(d),
      h = Math.min(l.length + 12, 32),
      W = Math.min(104, g.real.w - 2),
      thin = W < 92,
      P = thin ? 32 : 36,
      Z = thin ? 47 : 62,
      [x, y] = popup(g, 104, h, 'Sprints', 'q back'),
      i = Math.min(o.i, l.length - 1),
      q = l[i],
      sp = sprint(d),
      lines = [];
    [['Dates', thin ? 14 : 17], ['Points', P], ...(W > 66 ? [['Goal', Z]] : [])].forEach(([t, c]) =>
      g.put(x + c, y + 1, t, g_),
    );
    l.forEach((z, n) => {
      const t = z.past ? 'Finished' : z.i === 0 ? 'Now' : z.i === 1 ? 'Planned' : '';
      if (t && (n === 0 || t !== 'Finished')) lines.push([(yy) => g.put(x + 3, yy, t, z.past ? G : z.i ? '' : B, 1)]);
      lines.push([
        (yy) => {
          const on = n === i,
            p = z.past,
            goal = p ? p.goal : z.i ? z.p.goal : d.now.goal,
            c = p ? cap(d, p.weeks) : z.i ? cap(d, z.weeks) : sp.total,
            v = p ? p.done : z.i ? pts(d, d[z.p.id]) : sp.by[3],
            w = Math.min(10, Math.round((10 * v) / Math.max(1, p ? p.total : c)));
          if (on) g.sel(x + 1, yy, 102);
          g.put(x + 3, yy, `Sprint ${z.no}`, p && !on ? g_ : '', on);
          g.put(x + (thin ? 14 : 17), yy, span(z), g_);
          g.seq(x + P, yy, ...(thin ? [] : [['█'.repeat(w), p || !z.i ? G : B], ['░'.repeat(10 - w), g_], ' ']), [
            `${p ? `${v} done` : z.i ? `${v} of ${c}` : `${v} of ${c} done`}`,
            !p && v > c ? R : g_,
          ]);
          if (W > 66) g.put(x + Z, yy, cut(goal || 'no goal yet', W - Z - 2), goal && !p ? '' : g_);
        },
        n === i,
      ]);
    });
    scroll(g, lines, y + 2, h - 8);
    g.line(x + 1, y + h - 6, 102);
    const left = ['todo', 'prog', 'review'].flatMap((z) => d[z]).length;
    g.put(
      x + 3,
      y + h - 5,
      q.past
        ? `${q.past.done} of ${q.past.total} points were done.${q.past.mid && q.past.mid[0] ? ` ${midText(...q.past.mid)}.` : ''}`
        : q.i
          ? `${lenText(q.days)}. ${plural(d[q.p.id].length, 'item')} planned, ${freeIn(d, q.i) < 0 ? `${plural(-freeIn(d, q.i), 'point')} too many` : `room for ${plural(freeIn(d, q.i), 'more point')}`}. ${!d.now.idle ? `It can start when Sprint ${d.now.no} is completed` : q.i === 1 ? 's starts it, no sprint is running' : `Sprint ${d.plans[0].no} comes first`}.`
          : `Day ${d.now.day} of ${sp.days}. ${plural(d.done.length, 'item')} done, ${left} unfinished. Completing it asks if the next one should start.`,
    );
    g.put(
      x + 3,
      y + h - 4,
      d.past.length
        ? `The usual pace is ${pace(d)} points in two weeks, the average of the last three sprints.`
        : `No sprint is finished yet, so room is counted with ${pace(d)} points in two weeks.`,
      g_,
    );
    hints(
      g,
      y + h - 2,
      `a new sprint, ${q.past ? 'enter what was in it, ' : q.i ? (d.now.idle && q.i === 1 ? 's start it, ' : '') + 'enter plan it, r goal, t dates, x delete, ' : 'x complete it, enter board, r goal, t dates, '}j/k move, u undo`,
      x + 3,
    );
  }
  if (o.t === 'card') {
    g.split = 1;
    const it = d.items[o.k],
      up = it.parent,
      p = firstPr(d, o.k),
      bare = openBr(d, o.k),
      pl = placeOf(d, o.k),
      tall = 28 + Math.max(0, Math.min(3, rich(it.text || '', CT).length - 3)),
      [x, y] = popup(g, 88, tall, o.k, 'q back', Math.min(4, 32 - tall)),
      L = x + 3,
      X = x + 58,
      max = y + tall - 5,
      sel = cardAt(S, o),
      lk = links(it.text).length;
    g.seq(L, y + 2, [I[it.kind], KIND[it.kind]], ' ', [cut(it.title, CT), '', 1]);
    if (up) g.seq(L, y + 3, ['  in ', g_], [up, ''], [` ${cut(d.items[up].title, CT - 12)}`, g_]);
    else if (it.extra)
      g.put(
        L + 2,
        y + 3,
        cut(
          Object.entries(it.extra)
            .map(([a, b]) => `${a} ${b}`)
            .join(', '),
          CT,
        ),
        g_,
      );
    let z = y + (up ? 5 : 4);
    z =
      describe(
        g,
        L,
        z,
        it.text,
        CT,
        Math.max(
          3,
          max -
            z -
            (notes(d, o.k).length ? 7 : 6) -
            Math.min(3, Math.max(1, p.length + openBr(d, o.k).length)) -
            (up ? 0 : Math.max(1, Math.min(it.subs.length, 7)) + 1),
        ),
        sel < 0 ? sel + links(it.text).length : -1,
      ) + 1;
    if (!up) {
      const n = it.subs.length,
        show = Math.min(n, 7),
        from = Math.max(0, Math.min(sel - 3, n - show));
      g.put(L, z++, `Subtasks${n ? `  ${subsDone(d, o.k)} of ${n} done` : ''}`, '', 1);
      it.subs.slice(from, from + show).forEach((k, j) => {
        const q = d.items[k],
          done = q.st === 'done',
          on = from + j === sel;
        if (on) g.sel(x + 1, z, CT + 5);
        g.seq(
          L,
          z,
          [I.sub, done ? G : M],
          ' ',
          [k, g_],
          ' ',
          [cut(q.title, CT - 28), done ? g_ : '', on],
          ...(blocked(d, k) ? [' ', [I.block, R]] : []),
        );
        g.put(x + CT - 13, z, cut(q.who || 'nobody', 6), g_);
        g.right(x + CT + 5, z, PLACE[q.st]);
        z++;
      });
      if (!n) g.seq(L, z++, ['a', M, 1], [' adds the first one', g_]);
      z++;
    }
    const code = reposOf(d, o.k).length;
    if (!code) z--;
    else if (z < max) g.put(L, z++, 'Pull requests', '', 1);
    for (const [j, q] of p.entries())
      if (z < max) {
        const [t, c] = prState(q);
        if (sel === prFrom(d, o.k) + j) g.sel(x + 1, z, CT + 5);
        g.seq(L, z++, [I.pr + ' ', g_], cut(prName(q), 22).padEnd(14), ' ', [t, c]);
      }
    for (const b of bare)
      if (z < max) g.seq(L, z++, [I.branch + ' ', g_], cut(b.repo, 22).padEnd(14), [' branch only', g_]);
    if (code && !p.length && !bare.length && z < max)
      g.put(L, z++, !up && isDone(d, o.k) && brOf(d, o.k).length ? 'All merged' : 'None yet', g_);
    if (max - z > 1) z = lastNote(g, d, L, z + 1, CT, o.k) - 1;
    if (it.hist && max - z > 3) history(g, d, { id: o.k, own: 1 }, L, z + 1, CT, max - z - 1);
    const ep = d.epics.find((e) => e.n === epicOf(d, o.k)),
      rows = [
        ['Status', pl ? place(d, spot(d, o.k)) : [d.org.jira ? 'Done, not finished' : 'Closed', g_]],
        ['Who', [it.who || 'nobody yet', it.who ? '' : g_]],
        ['Priority', prioText(it)],
        [
          'Due',
          it.due
            ? [dueWord(d, it), isDone(d, o.k) ? '' : dueColor(d, it) === g_ ? '' : dueColor(d, it)]
            : ['no date', g_],
        ],
        up ? ['Part of', [up, '']] : ['Points', [it.pts == null ? 'none yet' : num(it.pts), it.pts == null ? g_ : '']],
        ['Epic', [cut(ep ? ep.n : 'none', 18), ep ? '' : g_]],
        ...(reposOf(d, o.k).length ? [['Repos', [cut(reposOf(d, o.k).join(', '), 17), '']]] : []),
        ['Made by', [cut(`${it.made[0]}, ${it.made[1] === 'now' ? 'now' : ago(it.made[1])}`, 18), '']],
      ];
    rows.push(['Time', timeText(S, o.k)]);
    const tl = it.labels && it.labels.length ? wrap(it.labels.join(', '), 18) : [];
    tl.slice(0, 2).forEach((t, i) =>
      rows.push([i ? '' : 'Labels', [i && tl.length > 2 ? cut(t + ' …………', 18) : t, '']]),
    );
    rows.forEach(([a, b], i) => {
      g.put(X, y + 2 + i, a, g_);
      g.put(X + 10, y + 2 + i, b[0], b[1]);
    });
    if (ep && !up) {
      const s = epic(d, ep);
      g.seq(X, y + (tl.length > 1 ? 13 : 12), ['The epic is ', g_], lateText(s, ep));
    }
    const bn = brOf(d, o.k).find((b) => b.name);
    if (bn) {
      g.put(X, y + 14, 'Branch', g_);
      wrap(bn.name, 27)
        .slice(0, 2)
        .forEach((t, i) => g.put(X, y + 15 + i, t));
    }
    {
      const l = rels(S, o.k),
        why = !isDone(d, o.k) && it.stuck;
      let q = y + 18;
      if (why) {
        g.seq(X, q, [I.block + ' ', R], ['Blocked', R, 1]);
        const w = wrap(why, 27);
        w.slice(0, 2).forEach((t, i) => g.put(X, q + 1 + i, i && w.length > 2 ? cut(t + ' …………', 27) : t));
        q += 1 + Math.min(w.length, 2);
      }
      if (l.length) {
        g.seq(X, q++, ['Links', '', 1], l.length > 5 ? [`  ${l.length - 5} more`, g_] : '');
        l.slice(0, Math.min(5, y + tall - 1 - q)).forEach((v, i) => {
          const on = sel === relFrom(d, o.k) + i;
          if (on) g.sel(X - 1, q, 29);
          g.seq(X, q++, [v.t + ' ', v.red ? R : g_], [v.id, v.red ? R : '', on]);
        });
      }
    }
    if (!pl) {
      hints(g, max + 1, 'x reopen it, c comments, h history', L);
      return;
    }
    hints(
      g,
      max + 3,
      `b branch, B link, T timer, W time spent${it.who === 'you' ? '' : follows(d, o.k) ? ', F stop following' : ', F follow'}`,
      L,
    );
    hints(
      g,
      max + 1,
      up
        ? 'd description, m move, w who, i priority, D due'
        : 'd describe, m move, p points, w who, e epic, t type, i priority, D due',
      L,
    );
    hints(
      g,
      max + 2,
      up
        ? `${sel ? 'j/k move, enter open' : `${lk ? 'k links, ' : ''}enter open ${up}`}, a another, r rename, h history, x remove`
        : `${lk || it.subs.length || p.length ? 'enter open, ' : ''}a subtask, ${it.subs.length ? 'space tick, ' : 'h history, '}r rename, x close`,
      L,
    );
  }
}
function issueCard(g, S, o) {
  // something in the Inbox, or something we sent
  g.split = 1;
  const d = S.d,
    z = o.sent && d.sent.find((q) => q.id === o.id),
    n = o.sent ? z && sentOf(d, z) : d.news.find((q) => q.id === o.id);
  if (!n) return;
  const own = z ? z.own : n.own,
    [x, y] = popup(g, 88, 25, n.id, 'q back', 4),
    L = x + 3,
    X = x + 58,
    subs = own ? d.items[n.id].subs.length : 0,
    h = histOf(d, { ...n, own }).length;
  g.seq(L, y + 2, [I[n.kind], KIND[n.kind]], ' ', [cut(n.title, CT), '', 1]);
  g.seq(L, y + 3, [
    z
      ? `  sent to team ${z.team}, ${ago(z.age)}`
      : n.back
        ? `  back from team ${n.back.team}, ${ago(n.age)}`
        : `  ${n.seen}, ${ago(n.age)}`,
    g_,
  ]);
  let v = describe(g, L, y + 5, n.text, CT, h ? 6 : 11, Math.min(o.i || 0, links(n.text).length - 1)) + 1;
  v = lastNote(g, d, L, v, CT, n.id);
  if (subs) {
    g.put(L, v, `It has ${plural(subs, 'subtask')}, which ${subs > 1 ? 'go' : 'goes'} with it.`, g_);
    v += 2;
  }
  history(g, d, { ...n, own }, L, v, CT, y + 21 - v);
  [
    [
      'Status',
      z
        ? z.st === 'taken'
          ? ['Taken', G]
          : ['Waiting', Y]
        : n.back
          ? [`Denied by ${n.back.team}`, R]
          : ['In the Inbox', Y],
    ],
    z ? ['Team', [z.team, '']] : ['From', [n.back && own ? 'you' : n.from, '']],
    ...(n.repo ? [['Repo', [n.repo, '']]] : []),
    ['Epic', [cut(n.epic || 'none yet', 18), n.epic ? '' : g_]],
    ['Priority', prioText(n)],
    ...(n.due ? [['Due', [dueWord(d, n), '']]] : []),
  ].forEach(([a, b], i) => {
    g.put(X, y + 2 + i, a, g_);
    g.put(X + 10, y + 2 + i, ...b);
  });
  const open = links(n.text).length ? 'enter open link, ' : '';
  if (z) {
    sentPanel(g, d, z, X, y + 9);
    hints(g, y + 22, `${open}${z.st === 'taken' ? 'x take it off the list' : 'x take it back'}`, L);
    return;
  }
  g.put(X, y + 9, n.back ? 'What now?' : 'Where should it go?', '', 1);
  [
    ...(flowing(d)
      ? [['ms', 'To do']]
      : [
          ['ms', 'This sprint'],
          ['mn', 'Next sprint'],
        ]),
    ['mb', 'Backlog'],
    ...(others(d).length ? [['mt', n.back ? 'Send it again' : 'Another team']] : []),
    ['x', outText(n).join(' ').trim()],
  ]
    .slice(d.now.idle ? 1 : 0)
    .filter(([k]) => k !== 'mn' || d.plans.length)
    .forEach(([k, t], i) => g.seq(X, y + 11 + i, [k.padEnd(4), M, 1], t));
  hints(g, y + 22, `m move to, c comments, ${open}i priority, e epic, x ${n.own ? 'close' : 'deny'}`, L);
}
function editor(g, S, o) {
  const both = o.say && S.ov.some((q) => q.t === 'talk'),
    H = o.say ? 6 : Math.max(3, Math.min(16, g.real.h - 10)),
    [x, y] = popup(
      g,
      88,
      o.say ? 14 : H + 8,
      o.say
        ? o.edit
          ? 'Change your comment'
          : prNamed(S.d, o.id)
            ? `Comment on ${o.id}, on GitHub`
            : `New comment on ${o.id}`
        : `Description of ${o.id}`,
      '',
      both ? 18 : o.say ? 9 : 5,
    ),
    l = vis(o.c, EW),
    i = lineOf(l, o.p),
    off = Math.max(0, Math.min(i - (H >> 1), l.length - H)),
    url = new Set();
  const t = o.c.join('');
  for (const q of links(t)) {
    const a = len(t.slice(0, q.at));
    for (let j = 0; j < len(t.slice(q.at, q.at + q.n)); j++) url.add(a + j);
  }
  l.slice(off, off + H).forEach(([s, e], j) => {
    for (let p = s; p < e; p++) g.put(x + 3 + p - s, y + 2 + j, o.c[p] === '\n' ? ' ' : o.c[p], url.has(p) ? B : '');
  });
  if (!o.c.length)
    g.put(
      x + 5,
      y + 2,
      prNamed(S.d, o.id)
        ? 'It shows up on the pull request.'
        : o.say
          ? 'Write a comment. @ and a name tells someone.'
          : 'What is this about?',
      g_,
    );
  const cx = x + 3 + o.p - l[i][0],
    cy = y + 2 + i - off,
    ch = o.p < l[i][1] ? o.c[o.p] : ' ';
  g.put(cx, cy, ch, 'black', 0, 'magenta');
  const e = y + H,
    fit = at_(S, o);
  if (off + H < l.length) g.right(x + 85, e + 2, [`${l.length - off - H} more below`, g_]);
  g.line(x + 1, e + 3, 86);
  if (fit.length) {
    g.seq(
      x + 3,
      e + 4,
      ...fit.slice(0, 7).flatMap(([n], j) => [[n, j ? g_ : C, !j], '  ']),
      ['  tab ', M, 1],
      [`writes ${fit[0][0]}`, g_],
    );
  } else if (prNamed(S.d, o.id))
    g.seq(
      x + 3,
      e + 4,
      [I.github + ' ', g_],
      [`This goes to GitHub, for everyone who can see ${prNamed(S.d, o.id).repo}. @ and a name tells someone.`, g_],
    );
  else
    g.put(
      x + 3,
      e + 4,
      o.say
        ? '@ and a name tells someone. You can paste links, pictures and item numbers too.'
        : 'Paste a link, a picture or a video. [Design](https://...) gives a link a name.',
      g_,
    );
  hints(
    g,
    e + 6,
    `ctrl+s ${o.pub ? 'post on GitHub' : o.say ? 'send' : 'save'}, ctrl+x leave, ctrl+o attach a file, ctrl+e your own editor`,
    x + 3,
  );
  if (!o.say) g.put(x + 3, e + 5, 'Only in this prototype: ctrl+g plays Mira changing this text too', g_);
}
function epicCard(g, S, o) {
  g.split = 1;
  const d = S.d,
    e = findEpic(d, o.n);
  if (!e) return;
  const s = epic(d, e),
    old = oldEpic(d, e.n),
    x = old ? null : lateBy(d, e),
    [px, y] = popup(g, 88, 28, 'Epic', 'q back', 4),
    L = px + 3,
    X = px + 58,
    max = y + 24,
    sel = epicAt(d, o),
    n = links(e.text).length,
    more = e.other ? 1 : 0;
  g.seq(L, y + 2, [I.epic, M], ' ', [e.n, '', 1]);
  let z =
    describe(
      g,
      L,
      y + 4,
      e.text,
      CT,
      Math.max(3, max - y - 8 - more - Math.max(1, Math.min(s.left.length, 7))),
      sel < 0 ? sel + n : -1,
    ) + 1;
  g.seq(
    L,
    z++,
    ['Still to do', '', 1],
    [`  ${plural(s.left.length + (e.other || 0), 'item')}, ${plural(s.pts, 'point')}`, g_],
  );
  const lines = s.left.map((k, j) => [
    (yy) => {
      const it = d.items[k],
        on = j === sel;
      if (on) g.sel(px + 1, yy, CT + 5);
      g.seq(
        L,
        yy,
        [I[it.kind], KIND[it.kind]],
        ' ',
        [k, g_],
        ' ',
        [cut(it.title, CT - 22), '', on],
        ...(blocked(d, k) ? [' ', [I.block, R]] : []),
      );
      g.right(px + CT + 5, yy, place(d, spot(d, k)));
    },
    j === sel,
  ]);
  const h = Math.min(lines.length, max - z - 1 - more);
  if (h > 0) {
    const rest = scroll(g, lines, z, h);
    z += h;
    if (rest > 0) g.seq(L, z++, [`  ${rest} more below`, g_]);
  }
  if (e.other) g.seq(L, z++, [I.story, C], ' ', [awayText(e), g_]);
  if (!s.left.length && !e.other)
    g.seq(
      L,
      z++,
      ...(s.empty
        ? [
            ['a', M, 1],
            [' adds the first item', g_],
          ]
        : [['Everything in this epic is done', g_]]),
    );
  const w = s.total ? Math.round((26 * s.done) / s.total) : 0;
  g.seq(X, y + 2, ['█'.repeat(w), G], ['░'.repeat(26 - w), g_]);
  [
    ['Done', [`${s.done} of ${s.total}`, '']],
    ['Status', old ? ['finished', G, 1] : lateText(s, e)],
    ['Owner', [e.who || 'nobody yet', e.who ? '' : g_]],
    ['Started', [dstr(e.start), '']],
    ['Target', e.goal ? [dstr(e.goal), ''] : ['no date yet', g_]],
    ...(s.left.length ? [['Will end', [dstr(s.end), s.over > 0 ? R : '']]] : []),
  ].forEach(([a, b], i) => {
    g.put(X, y + 4 + i, a, g_);
    g.put(X + 10, y + 4 + i, ...b);
  });
  if (x) {
    g.put(X, y + 12, 'Why it is late', '', 1);
    let v = y + 13;
    const say = (t) =>
        wrap(t, 27).forEach((q) => {
          if (v < y + 19) g.put(X, v++, q, g_);
        }),
      few = (l) => (l.length > 3 ? plural(l.length, 'item') : l.join(', '));
    if (x.after.length) say(`${few(x.after)} ${x.after.length > 1 ? 'end' : 'ends'} after its date.`);
    if (x.stuck.length) say(`${few(x.stuck)} ${x.stuck.length > 1 ? 'are' : 'is'} blocked.`);
  }
  const cm = notes(d, e.n, 1).length;
  g.seq(
    X,
    y + 20,
    ['Comments', '', 1],
    [cm ? `  ${cm}   ` : '   ', g_],
    ['c', M, 1],
    [cm ? ' opens' : ' writes one', g_],
  );
  if (old) {
    hints(g, y + 25, 'x open it again, c comments', L);
    return;
  }
  hints(g, y + 25, `d description, r rename, a add item, t dates, w owner, x finish`, L);
  hints(g, y + 26, `${n || s.left.length ? 'j/k move, enter open, ' : ''}u undo`, L);
}
const about = (f) => [f.w && `${f.w} x ${f.h}`, f.secs && `${f.secs} seconds`, f.size].filter(Boolean).join(', ');
function viewer(g, S, o) {
  // the picture itself is drawn over the empty middle: by the terminal in the app, by build.mjs in the prototype
  const f = S.files[o.name],
    i = o.all.indexOf(o.name);
  g.clear(0, 0, g.w, g.h);
  g.seq(2, 0, [I.pic + ' ', M], [o.name, '', 1], [`   ${about(f)}`, g_]);
  if (o.all.length > 1) g.right(g.R, 0, [`${i + 1} of ${o.all.length}`, g_]);
  hints(
    g,
    g.h - 2,
    `q back, ${o.all.length > 1 ? 'h/l other pictures, ' : ''}o open in your own picture viewer, x take it off the item`,
  );
}
const media = (S) => ({
  view: S.ov.filter((o) => o.t === 'view').map((o) => S.files[o.name])[0],
  win: S.ov
    .filter((o) => o.t === 'win')
    .map((o) => ({
      ...S.files[o.name],
      name: o.name,
      app: isVideo(o.name) ? 'your video player' : 'your picture viewer',
    }))[0],
});
function noCode(g, S) {
  // a team made by hand starts without repositories
  g.box(0, 4, g.w, g.B - 4, 'Dev', '', true);
  g.put(3, 7, `${S.d.team} has no repositories, so there is nothing to show here.`);
  g.put(3, 9, 'A repository shows up by itself once a branch or pull request in it carries', g_);
  g.put(3, 10, `one of your numbers, like ${tm(S.d).key}-12. b on an item makes such a branch.`, g_);
  g.put(3, 12, 'An admin can also add one here.', g_);
  hints(g, g.h - 3, 'a add a repository, 1 to 6 go to a tab, S switch team, / find, : command, ? all keys');
}
const BIG = [home, board, backlog, epics, issues],
  DEV = [overview, prs, repos, vulns, deploys];
function render(S, w = 120, h = 34) {
  REF = (t) => refOf(S, t);
  GIT = S.org.git || 'GitHub';
  HOURS = hours(S.d);
  const g = new Grid(w, h);
  MARKED = S.sel || [];
  EW = Math.min(81, w - 9);
  CT = w < 75 ? Math.min(50, w - 8) : Math.min(50, w - 38);
  if (w < 60 || h < 20) {
    const l = ['Lazyagile needs a window of at least 60x20.', `This one is ${w}x${h}.`].flatMap((t) =>
      wrap(t, Math.max(8, w - 2)),
    );
    l.forEach((t, i) => g.put(Math.max(0, (w - len(t)) >> 1), Math.max(0, (h - l.length) >> 1) + i, t, i ? g_ : ''));
    return g;
  }
  if (S.ov.some((o) => o.out)) {
    for (const o of S.ov) overlay(g, S, o);
    const p = S.ov[S.ov.length - 1];
    if (p.t === 'prompt') status(g, S);
    else if (S.toast) g.put(2, g.h - 2, cut(S.toast, g.w - 4), Y);
    g.seq(2, 0, [I.run, M], ' ', ['lazyagile', '', 1]);
    if (S.sized) g.right(g.R, 0, [`${g.w}x${g.h}`, g_]);
    return g;
  }
  head(g, S);
  if (S.tab === 5) (tm(S.d).repos.length ? DEV[S.view] : noCode)(g, S);
  else BIG[S.tab](g, S);
  MARKED = [];
  const editing = S.ov.some((o) => o.t === 'edit');
  for (const o of S.ov)
    if (editing && o.t === 'talk' && h < 32) continue;
    else if (!editing || !['card', 'issue', 'epic', 'pr'].includes(o.t)) overlay(g, S, o);
  status(g, S);
  if (S.bubble) {
    const w = 50,
      x = g.w - w - 1;
    g.clear(x, 0, w, 5);
    g.box(x, 0, w, 5, 'Lazyagile', 'on your desktop', true, Y);
    g.seq(x + 2, 2, [I.bell + '  ', Y], [cut(S.bubble.a, w - 8), '', 1]);
    g.put(x + 5, 3, cut(S.bubble.b, w - 8), g_);
  }
  return g;
}
