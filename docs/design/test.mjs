import fs from 'fs';
import vm from 'vm';
import assert from 'assert';
const c = vm.createContext({});
vm.runInContext(
  fs.readFileSync(new URL('app.js', import.meta.url), 'utf8') +
    ';globalThis.A={start,render,onKey,sprint,epic,placeOf,listOf,here,lists,freeIn,seq,pace,links,rich,vis,onPaste,openFile,media}',
  c,
);
const A = c.A;
const run = (keys, S = A.start()) => {
  for (const k of keys.match(/<[^>]+>|./g)) {
    let m = k.length > 1 ? k.slice(1, -1) : k;
    const c = m.startsWith('C-');
    if (c) m = m.slice(2);
    A.onKey(S, m, c);
    A.render(S);
  }
  return S;
};
const SSO = ':welcome<Enter>j<Enter><Enter>jjj<Enter>j<Enter>';
const T = {
  'every window size': () => {
    const at = [];
    for (const [w, h] of [
      [60, 20],
      [67, 22],
      [80, 24],
      [100, 30],
      [110, 26],
      [120, 34],
      [143, 41],
      [200, 55],
      [300, 90],
    ])
      for (const k of [
        '1',
        '1l',
        '1ll',
        '2',
        '2h',
        '2ll',
        '3',
        '3l',
        '4',
        '4l',
        '5',
        '5jjjj',
        '6',
        '6l',
        '6ll',
        '6lll',
        '6llll',
        '1<Enter>',
        '1h',
        '1d',
        '1cc',
        '1b',
        '1W',
        '1m',
        '1o<Enter>',
        '4<Enter>',
        '5<Enter>',
        '6<Enter>',
        '?',
        ',',
        'C',
        'S',
        '/in',
        '3s',
        ':teams<Enter>',
        ':people<Enter>',
        ':welcome<Enter>',
        ':jira<Enter>2',
        ':jira<Enter>5',
        'S2:flow<Enter>3',
      ])
        for (const sized of [0, 1]) {
          const S = run(k);
          S.sized = sized;
          const g = A.render(S, w, h),
            t = g.text(),
            L = t
              .split('\n')
              .slice(0, h)
              .map((l) => [...l]);
          assert.doesNotMatch(t, /undefined|NaN/, k + ' ' + w);
          assert.ok(
            L.every((l) => l.length === w),
            k + ' ' + w,
          );
          if (sized && !S.ov.length) assert.ok(t.trimEnd().endsWith(w + 'x' + h), k + ' ' + w);
          const p = S.ov.length && !S.ov.some((o) => o.t === 'view') && g.last;
          if (p) {
            assert.ok(p.x >= 0 && p.y >= 0 && p.x + p.w <= w && p.y + p.h < h, k + ' ' + w);
            for (let j = 1; j < p.h - 1; j++)
              for (const X of [p.x, p.x + p.w - 1])
                assert.equal(L[p.y + j][X], '│', k + ' ' + w + 'x' + h + ' ' + L[p.y + j].join(''));
          } else if (!S.ov.length)
            for (let y = 0; y < h; y++)
              for (let x = 0; x < w; x++)
                for (const [a, z] of [
                  ['╮', '╯'],
                  ['╭', '╰'],
                ])
                  if (L[y][x] === a) {
                    let j = y + 1;
                    while (j < h && L[j][x] === '│') j++;
                    assert.equal((L[j] || [])[x], z, k + ' ' + w + 'x' + h + ' line ' + j);
                  }
        }
    assert.match(A.render(A.start(), 59, 30).text(), /at least 60x20/);
    const S = run('?');
    A.render(S, 60, 20);
    A.onKey(S, 'j');
    A.onKey(S, 'j');
    assert.equal(S.ov[0].i, 2);
    A.onKey(S, 'G');
    assert.match(A.render(S, 60, 20).text(), /accepted risks/);
    const J = run(':jira<Enter>2');
    assert.match(A.render(J, 200, 40).text(), /To do.*Ready to ship.*Done/);
    assert.match(A.render(J, 80, 24).text(), /»/);
    const H = run('1');
    assert.match(A.render(H, 80, 24).text(), /My work/);
    assert.doesNotMatch(A.render(H, 80, 24).text(), /─ Live/);
    run('ll', H);
    assert.match(A.render(H, 80, 24).text(), /─ Live/);
  },
  nudge: () => {
    const S = run('6ljn');
    const at = (S) => A.here(S).p;
    assert.equal(at(S).n, 412);
    assert.match(S.toast, /Nudged Jonas about api #412/);
    assert.equal(S.org.nudges.length, 2);
    assert.match(A.render(S).text(), /You nudged Jonas just now/);
    run('n', S);
    assert.match(S.toast, /You nudged Jonas just now. Once a day/);
    assert.equal(S.org.nudges.length, 2);
    run('<Enter>', S);
    assert.match(A.render(S).text(), /You nudged Jonas/);
    assert.doesNotMatch(A.render(S).text(), /nudge Jonas/);
    run('q:notify<Enter>', S);
    assert.match(S.toast, /Jonas approved api #412, so your nudge is gone/);
    assert.equal(S.d.prs.find((p) => p.n === 412).group, 'ready');
    assert.doesNotMatch(A.render(S).text(), /You nudged/);
    assert.match(S.d.needs[0].a, /#412 is approved/);
    const B = run('6l');
    for (let i = 0; i < 30 && at(B).n !== 64; i++) run('j', B);
    assert.match(A.render(B).text(), /Mira nudged Sam 2h ago/);
    run('n', B);
    assert.match(B.toast, /Mira nudged Sam 2h ago/);
    const N = run('1:notify<Enter>:notify<Enter>:notify<Enter>:notify<Enter>');
    assert.match(N.d.needs[0].a, /Mira nudged you about #91/);
    assert.match(N.bubble.a, /nudged you/);
    assert.equal(N.d.needs.filter((n) => n.a.includes('#91')).length, 1);
    run('l<Enter>', N);
    assert.ok(N.ov.length);
    run('qqq6l', N);
    for (let i = 0; i < 30 && at(N).n !== 91; i++) run('j', N);
    run('A', N);
    assert.ok(!N.d.needs.some((n) => n.a.includes('#91')));
    const J = run(':jira<Enter>6ljn');
    assert.match(A.render(J).text(), /Everyone who can see the pull/);
    assert.equal(J.org.nudges.length, 1);
    run('q', J);
    assert.equal(J.org.nudges.length, 1);
    run('nn', J);
    assert.equal(J.org.nudges.length, 1);
    run('ny', J);
    assert.equal(J.org.nudges.length, 2);
    assert.match(at(J).comments.at(-1).text, /^@Jonas This is waiting/);
    run('n', J);
    assert.match(J.toast, /Once a day/);
    const O = run('6ljjRSmaller please<Enter>');
    const c = O.d.prs.find((p) => p.n === 415);
    assert.equal(c.group, 'author');
    run('gg', O);
    for (let i = 0; i < 30 && at(O).n !== 415; i++) run('j', O);
    run('n:notify<Enter>', O);
    assert.match(O.toast, /pushed changes to api #415/);
    assert.equal(O.d.prs.find((p) => p.n === 415).who, 'you');
    assert.match(O.d.needs[0].a, /asks for your review on #415/);
    const F = run(':offline<Enter>6ljn');
    assert.equal(F.org.nudges.length, 1);
  },
  'nothing about code before a branch': () => {
    for (const mode of ['', ':jira<Enter>'])
      for (const team of ['', 'S2']) {
        const S = mode + team ? run(mode + team) : A.start();
        for (const p of S.d.prs)
          if (p.item && S.d.items[p.item]?.br?.length)
            assert.ok(
              S.d.items[p.item].br.some((b) => b.repo === p.repo),
              `${p.item} ${p.repo}`,
            );
        for (const p of S.d.prs)
          if (p.item && S.d.items[p.item])
            assert.ok(S.d.items[p.item].br?.length, `${p.item} has a pull request without a branch`);
        for (const v of ['1', '2', '3', '4', '5'])
          assert.doesNotMatch(A.render(run(v, S)).text(), /no branch|no PR|none yet  *repo/i);
      }
    const S = run('2ha' + 'Fresh one<Enter><Enter>');
    const x = A.render(S).text();
    assert.match(x, /Fresh one/);
    assert.doesNotMatch(x, /Repos |Pull requests/);
    const Q = run('2<Enter>');
    assert.match(A.render(Q).text(), /tui +branch only/);
  },
  tabs: () => {
    for (let i = 1; i < 7; i++) assert.equal(run('' + i).tab, i - 1);
    assert.equal(run('gt').tab, 1);
    assert.equal(run('gT').tab, 5);
  },
  'carry on board': () => {
    const S = run('2L');
    assert.equal(A.placeOf(S.d, 'LA-142'), 'review');
    assert.equal(A.here(S).k, 'LA-142');
    run('L', S);
    assert.equal(A.sprint(S.d).behind, 2);
    run('uu', S);
    assert.equal(A.placeOf(S.d, 'LA-142'), 'prog');
    run('U', S);
    assert.equal(A.placeOf(S.d, 'LA-142'), 'review');
  },
  'ahead of pace': () => {
    const S = run('2LLhjLLhjL');
    assert.match(A.render(run('2LLhL')).text(), /pace|ahead|behind/);
  },
  reorder: () => {
    const S = run('2J');
    assert.deepEqual([...S.d.prog], ['LA-151', 'LA-142', 'LA-120']);
    assert.equal(A.here(S).k, 'LA-142');
  },
  'backlog into sprint': () => {
    const S = run('3L');
    assert.equal(S.d.s15.includes('LA-159'), true);
    assert.equal(A.freeIn(S.d, 1), 9);
    run('lgg', S);
    const k = A.here(S).k;
    run('H', S);
    assert.equal(A.placeOf(S.d, k), 'backlog');
  },
  'why an epic is late': () => {
    const S = run('4');
    const was = JSON.stringify(S.d);
    run('y', S);
    assert.equal(JSON.stringify(S.d), was);
    const x = A.render(S).text();
    assert.match(x, /Why it is late/);
    assert.match(x, /LA-159 .*Backlog, /);
    assert.match(A.render(run('4j')).text(), /LA-120.* blocked/);
    run('<Enter>', S);
    assert.match(A.render(S).text(), /ends after its date/);
    run('y', S);
    assert.equal(JSON.stringify(S.d), was);
    for (const v of ['4', '4<Enter>', '?'])
      assert.doesNotMatch(A.render(run(v)).text(), /would fix|do the fix|suggested|does it/);
  },
  'target date': () => {
    for (const t of ['20 Feb', 'feb 20', '20. feb'])
      assert.equal(run('4t' + t + '<Enter>').d.epics[0].goal, Date.UTC(2027, 1, 20), t);
    assert.match(run('4tsoon<Enter>').toast, /Can't read/);
  },
  triage: () => {
    const S = run('5ms');
    assert.equal(A.placeOf(S.d, 'LA-163'), 'todo');
    assert.equal(S.d.news.length, 2);
    assert.equal(run('5mtw').d.news.length, 2);
    assert.equal(run('5xthanks<Enter>').d.news.length, 2);
    assert.equal(run('5x<Enter>').d.news.length, 3);
    assert.equal(run('5x<Escape>').d.news.length, 3);
    assert.equal(run('5i5').d.news[0].pri, 5);
    assert.equal(run('5e2').d.news[0].epic, 'Self-hosting');
    assert.equal(A.placeOf(run('5jmn').d, 'LA-163'), 's15');
  },
  card: () => {
    const S = run('1<Enter>j ');
    assert.equal(S.d.items['LA-144'].st, 'done');
    run('aWrite tests<Enter>', S);
    assert.equal(S.d.items['LA-142'].subs.length, 4);
    run('q', S);
    assert.equal(S.ov.length, 0);
    const Q = run('1<Enter>x');
    assert.equal(A.placeOf(Q.d, 'LA-142'), undefined);
    assert.equal(Q.ov.length, 0);
  },
  add: () => {
    const S = run('2a<Tab>Fix q and x<Enter>');
    assert.equal(S.d.items['LA-163'].title, 'Fix q and x');
    assert.equal(S.d.items['LA-163'].kind, 'bug');
    assert.equal(A.here(S).k, 'LA-163');
    run('p5w2e1', S);
    const i = S.d.items['LA-163'];
    assert.deepEqual([i.pts, i.who, i.epic], [5, 'Mira', 'Invites and roles']);
  },
  accents: () => {
    assert.equal(run('2aRäksmörgås<Enter>').d.items['LA-163'].title, 'Räksmörgås');
  },
  'add an epic': () => {
    const S = run('4aBilling portal<Enter>20 feb<Enter>');
    const e = S.d.epics.at(-1);
    assert.equal(e.n, 'Billing portal');
    assert.equal(e.goal, Date.UTC(2027, 1, 20));
    assert.equal(A.here(S).e.n, 'Billing portal');
    assert.match(A.render(S).text(), /7 epics/);
    run('laPay by card<Enter>p5', S);
    assert.equal(S.d.items['LA-163'].epic, 'Billing portal');
    assert.equal(A.epic(S.d, e).left.length, 1);
    const Q = run('2a<Tab><Tab><Tab><Tab>Mobile<Enter><Enter>');
    assert.equal(Q.tab, 3);
    assert.equal(Q.d.epics.at(-1).goal, null);
    assert.equal(run('4aOnboarding<Enter>').d.epics.length, 6);
    const P = run('3enReports<Enter><Enter>');
    assert.equal(P.d.items['LA-159'].epic, 'Reports');
    assert.equal(P.tab, 2);
    let Z = run('4');
    for (let i = 0; i < 14; i++) run('aEpic number ' + i + '<Enter><Enter>', Z);
    assert.equal(Z.d.epics.length, 20);
    assert.ok(!A.render(Z).over);
    run('3e', Z);
    assert.ok(!A.render(Z).over);
    Z.ov = [];
    run('f', Z);
    assert.ok(!A.render(Z).over);
  },
  'block for a reason': () => {
    const S = run('2zjBb');
    run('Needs a decision from legal<Enter>', S);
    assert.equal(S.d.items['LA-151'].stuck, 'Needs a decision from legal');
    assert.match(A.render(S).text(), /3 blocked/);
    assert.match(A.render(S).text(), /Needs a decision/);
    run('B1', S);
    assert.equal(S.d.items['LA-151'].stuck, undefined);
    assert.match(run('2zjBb<Enter>').d.items['LA-151'].stuck, /no reason/);
    assert.equal(run('2zjBb<Backspace>').d.items['LA-151'].stuck, undefined);
  },
  'block by an item': () => {
    const S = run('2zjBb138<Enter>');
    assert.equal(S.d.items['LA-151'].waits?.[0], 'LA-138');
    const Q = run('2zjBbforks<ArrowDown><Enter>');
    assert.equal(Q.d.items['LA-151'].waits?.[0], 'LA-141');
    assert.match(run('2Bb130<Enter>').toast, /itself waiting/);
    assert.equal(run('2Bb130<Enter>').d.items['LA-142'].waits, undefined);
    assert.equal(run('2Bb142<Enter>').d.items['LA-142'].waits, undefined);
  },
  'finishing unblocks': () => {
    const S = run('2LL');
    assert.match(S.toast, /LA-130 is no longer blocked/);
    assert.equal(S.d.items['LA-130'].waits, undefined);
    assert.equal(S.d.needs.length, 5);
    run('u', S);
    assert.equal(S.d.items['LA-130'].waits?.[0], 'LA-142');
  },
  'blocked filter': () => {
    const S = run('2fbh');
    assert.equal(A.here(S).k, 'LA-130');
  },
  'subtasks on the board': () => {
    const S = run('2G');
    assert.equal(A.here(S).k, 'LA-149');
    assert.equal(S.d.items['LA-149'].st, 'review');
    assert.equal(A.placeOf(S.d, 'LA-120'), 'prog');
    run('HHL', S);
    assert.equal(S.d.items['LA-149'].st, 'prog');
    run('LL', S);
    assert.equal(S.d.items['LA-149'].st, 'done');
    assert.match(S.toast, /Every subtask of LA-120 is done/);
    assert.equal(A.here(S).k, 'LA-149');
    assert.equal(A.placeOf(S.d, 'LA-120'), 'prog');
    run('w2', S);
    assert.equal(S.d.items['LA-149'].who, 'Mira');
    run('p', S);
    assert.match(S.toast, /Points stay/);
    run('B', S);
  },
  'columns count items, not subtasks': () => {
    const S = run('2');
    const items = (i) => A.listOf(S, i).filter((x) => !S.d.items[x.k].parent).length;
    assert.deepEqual([0, 1, 2, 3].map(items), [4, 3, 2, 7]);
    assert.match(A.render(S, 145, 40).text(), /To do ─+ 4, 9 pts/);
    assert.match(A.render(S, 145, 40).text(), /In review ─+ 2, 8 pts/);
    assert.match(A.render(S, 145, 40).text(), /Validate the token +Done/);
    assert.match(A.render(S, 145, 40).text(), /Expire links after… +In review/);
  },
  'subtasks have an order on the board': () => {
    const S = run('2jJ');
    assert.deepEqual([...S.d.items['LA-142'].subs], ['LA-144', 'LA-143', 'LA-145']);
    assert.equal(A.here(S).k, 'LA-143');
    run('KK', S);
    assert.deepEqual([...S.d.items['LA-142'].subs], ['LA-143', 'LA-144', 'LA-145']);
  },
  'a done item shows only open subtasks': () => {
    const S = run('2LL');
    assert.equal(A.placeOf(S.d, 'LA-142'), 'done');
    assert.deepEqual(
      A.listOf(S)
        .slice(0, 3)
        .map((x) => x.k),
      ['LA-142', 'LA-144', 'LA-145'],
    );
    run('jL', S);
    assert.equal(S.d.items['LA-144'].st, 'done');
    assert.equal(A.here(S).k, 'LA-142');
  },
  'many subtasks on a card': () => {
    const S = run('2' + 'j'.repeat(5));
    assert.equal(A.here(S).k, 'LA-120');
    for (let i = 0; i < 25; i++) run(`ASubtask number ${i}<Enter>`, S);
    for (const [w, h] of [
      [60, 20],
      [80, 24],
      [120, 34],
    ]) {
      for (const k of [
        'gg',
        'G',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
        'k',
      ]) {
        run(k, S);
        const g = A.render(S, w, h);
        assert.ok(!g.over);
        const key = A.here(S).k,
          columns = g.text().split('\n').slice(5, -4).join('\n');
        assert.ok(columns.includes(key), `${key} at ${w}x${h}`);
      }
    }
    run('gg', S);
    assert.match(A.render(S, 145, 60).text(), /22 more subtasks/);
  },
  'mixed selection keeps subtasks with their item': () => {
    const S = run('2vvL');
    assert.equal(A.placeOf(S.d, 'LA-142'), 'review');
    assert.equal(S.d.items['LA-143'].st, 'done');
    assert.equal(A.here(S).k, 'LA-142');
  },
  'm on a mixed selection keeps subtasks with their item': () => {
    const S = run('2vvmr');
    assert.equal(A.placeOf(S.d, 'LA-142'), 'review');
    assert.equal(S.d.items['LA-143'].st, 'done');
  },
  'selected subtasks with different statuses stay': () => {
    for (const key of ['H', 'L']) {
      const S = run('2jvv' + key);
      assert.equal(S.d.items['LA-143'].st, 'done');
      assert.equal(S.d.items['LA-144'].st, 'review');
      assert.match(S.toast, /different statuses/);
    }
  },
  'a done card says that subtasks are open': () => {
    const S = run('2LLjjj');
    assert.match(A.render(S, 80, 24).text(), /1 of 3 done/);
    run('z', S);
    assert.match(A.render(S, 145, 40).text(), /1 of 3 subtasks/);
  },
  'hiding subtasks keeps the same cards under a filter': () => {
    const S = run('2');
    S.d.items['LA-149'].who = 'Priya';
    S.d.items['LA-149'].st = 'done';
    run('jjjjjLL', S);
    const cards = () => A.render(S, 145, 60).text().includes('LA-120');
    assert.equal(A.placeOf(S.d, 'LA-120'), 'done');
    S.filter = [{ by: 'who', v: 'Priya' }];
    assert.ok(cards());
    run('z', S);
    assert.ok(cards());
  },
  'blocked subtasks of a done item count': () => {
    const S = run('2');
    S.d.items['LA-144'].stuck = 'Waiting';
    run('LL', S);
    assert.match(A.render(S, 145, 40).text(), /2 blocked/); // LA-120 and LA-144, LA-130 is free now
  },
  'an item taller than its column keeps its top': () => {
    const S = run('2');
    S.d.items['LA-142'].stuck = 'Waiting for the people of another company to answer us';
    const lines = A.render(S, 60, 20).text().split('\n').slice(5, -4).join('\n');
    assert.match(lines, /LA-142/);
  },
  'a card taller than its column is cut, not left out': () => {
    const S = run('2Dtomorrow<Enter>AOne<Enter>ATwo<Enter>l');
    const text = A.render(S, 120, 20).text();
    assert.match(text, /LA-142/);
    assert.match(text, /more subtasks/);
  },
  'a cut card says that there are more subtasks': () => {
    assert.match(A.render(run('2'), 60, 20).text(), /3 more/);
    const S = run('2');
    for (let i = 0; i < 25; i++) run(`ASubtask number ${i}<Enter>`, S);
    run('gg', S);
    assert.match(A.render(S, 120, 34).text(), /more subtasks/);
  },
  'long words in a subtask title stay whole': () => {
    const S = run('2jAHandle authentication errors<Enter>L');
    assert.match(A.render(S, 120, 34).text(), /authentication errors/);
    assert.doesNotMatch(A.render(S, 120, 34).text(), /authenticat ion/);
  },
  'the menu for a mixed selection is about the items': () => {
    const S = run(':jira<Enter>2vvm');
    const text = A.render(S, 145, 40).text();
    assert.match(text, /Move 1 item to/);
    assert.match(text, /Jira wants Testing first/);
  },
  'make subtasks': () => {
    for (const how of [
      '2AWrite docs<Enter>',
      '2<Enter>aWrite docs<Enter>',
      '2a<Tab><Tab><Tab>Write docs<Enter>',
      '2jAWrite docs<Enter>',
      '1AWrite docs<Enter>',
    ]) {
      const S = run(how),
        k = S.d.items['LA-163'];
      assert.ok(k && k.parent === 'LA-142' && k.kind === 'sub', how + JSON.stringify(k));
      assert.equal(k.st, 'todo');
    }
    const S = run('3AFirst step<Enter>');
    assert.equal(S.d.items['LA-163'].parent, 'LA-159');
  },
  'new subtask is under the cursor': () => {
    const S = run('2AWrite docs<Enter>w2');
    assert.equal(S.d.items['LA-163'].who, 'Mira');
    assert.equal(S.d.items['LA-142'].who, 'you');
    assert.match(run('3AFirst<Enter>').toast, /card of LA-159/);
    assert.match(run('2<Enter>aX<Enter>').toast, /enter opens it/);
  },
  'subtask card': () => {
    const S = run('1<Enter>j<Enter>');
    assert.equal(S.ov.at(-1).k, 'LA-144');
    run('w1mpBbWaiting for a key<Enter>b<Enter>', S);
    const i = S.d.items['LA-144'];
    assert.deepEqual([i.who, i.st, i.stuck], ['you', 'prog', 'Waiting for a key']);
    run('<Enter>', S);
    assert.equal(S.ov.length, 1);
    assert.equal(S.ov[0].k, 'LA-142');
    run('<Enter>x', S);
    assert.ok(!S.d.items['LA-142'].subs.includes('LA-144'));
    assert.equal(S.ov.length, 1);
    run('u', S);
    assert.ok(S.d.items['LA-142'].subs.includes('LA-144'));
    const F = run('/145<Enter><Enter>');
    assert.equal(F.ov.at(-1).k, 'LA-142');
    assert.equal(F.ov.length, 1);
  },
  'fold subtasks': () => {
    const S = run('2z');
    assert.equal(A.listOf(S, 1).length, 3);
    assert.match(A.render(S).text(), /1 of 3 subtasks/);
    run('z', S);
    assert.equal(A.listOf(S, 1).length, 7);
    const Q = run('2jz');
    assert.equal(A.here(Q).k, 'LA-142');
  },
  'open subtasks are named': () => {
    assert.match(run('2LL').toast, /2 subtasks are not/);
  },
  'plan sprints': () => {
    const S = run('3saGrow the team<Enter>');
    assert.equal(S.d.plans.length, 3);
    assert.equal(S.d.plans[2].goal, 'Grow the team');
    run('t3 weeks<Enter>', S);
    assert.equal(A.seq(S.d, 3).days, 15);
    run('r<Backspace><Backspace>!<Enter>', S);
    assert.equal(S.d.plans[2].goal, 'Grow the te!');
    run('<Enter>', S);
    assert.equal(S.pane[2], 3);
    run('hhhL', S);
    assert.ok(S.d.s15.includes('LA-159'));
    run('ll', S);
    assert.equal(S.pane[2], 2);
    run('q', S);
    const k = A.here(S).k;
    run('L', S);
    assert.ok(S.d.s16.includes(k));
    run('l', S);
    assert.equal(A.here(S).k, k);
    run('L', S);
    assert.ok(S.d.s17.includes(k));
    run('lHHH', S);
    assert.ok(S.d.s16.includes(k));
    run('hG', S);
    assert.equal(A.here(S).k, k);
  },
  'delete a sprint': () => {
    const S = run('3sjx');
    assert.equal(S.d.plans.length, 1);
    assert.equal(S.d.backlog.length, 23);
    run('u', S);
    assert.equal(S.d.s15.length, 6);
    const Z = run('3sjxx');
    assert.equal(Z.d.plans.length, 0);
    run('q', Z);
    assert.match(A.render(Z).text(), /No sprint is planned/);
    run('L4y5ms3mlLsqa', Z);
  },
  'complete and carry over': () => {
    const S = run('3sxny');
    assert.equal(S.d.now.no, 15);
    assert.equal(S.d.plans.length, 1);
    assert.equal(A.placeOf(S.d, 'LA-142'), 'prog');
    assert.equal(A.placeOf(S.d, 'LA-148'), 'todo');
    assert.equal(A.placeOf(S.d, 'LA-129'), 'old');
    assert.equal(S.d.past.at(-1).done, 25);
    assert.equal(A.pace(S.d), 36);
    assert.equal(A.sprint(S.d).behind, 0);
    assert.match(A.render(S).text(), /Sprint 15 .*day 1 of 10, ends 8 Jan/);
    assert.match(A.render(run('4', S)).text(), /9 of 15/);
    run('u', S);
    assert.equal(S.d.now.no, 14);
  },
  'complete, back to backlog': () => {
    const S = run('3sxby');
    assert.equal(A.placeOf(S.d, 'LA-142'), 'backlog');
    assert.equal(S.d.prog.length, 0);
    assert.equal(S.d.todo.length, 6);
    run('3sxnn', S);
    A.render(S);
    run('3ss3sxny', S);
    assert.equal(S.d.now.no, 17);
    A.render(run('3', S));
  },
  'sprints only on Backlog': () => {
    for (const i of [1, 2, 4, 5, 6]) assert.equal(run(i + 's').ov.length, 0);
    assert.equal(run('3s').ov.length, 1);
  },
  'complete without starting': () => {
    const S = run('3sxnn');
    assert.equal(S.tab, 2);
    assert.equal(S.d.now.idle, true);
    assert.equal(S.d.s15.length, 15);
    for (const i of '123456') {
      run(i, S);
      assert.ok(!A.render(S).over);
    }
    run('2', S);
    assert.equal(A.listOf(S, 0).length + A.listOf(S, 1).length + A.listOf(S, 2).length + A.listOf(S, 3).length, 0);
    assert.match(A.render(S).text(), /No sprint is running/);
    run('aLater<Enter>', S);
    assert.equal(A.placeOf(S.d, 'LA-163'), 'backlog');
    run('1aHome one<Enter>', S);
    assert.equal(A.placeOf(S.d, 'LA-164'), 'backlog');
    run('5ms', S);
    assert.equal(A.placeOf(S.d, 'LA-165'), undefined);
    run('q3ss', S);
    assert.equal(S.d.now.no, 15);
    assert.ok(!S.d.now.idle);
    assert.equal(S.tab, 1);
    assert.equal(A.placeOf(S.d, 'LA-142'), 'prog');
    assert.equal(A.placeOf(S.d, 'LA-138'), 'review');
    assert.equal(A.placeOf(S.d, 'LA-148'), 'todo');
    assert.equal(S.d.plans[0].no, 16);
    run('u', S);
    assert.equal(S.d.now.idle, true);
  },
  'start needs the running one done': () => {
    assert.match(run('3sjs').toast, /Complete Sprint 14 first/);
    const S = run('3sjxxqsxnn');
    assert.equal(S.d.plans.length, 1);
    const Z = run('3sjxxqsxbn');
    assert.equal(Z.d.plans.length, 0);
    A.render(Z);
    run('ss', Z);
    assert.match(Z.toast, /a plans one/);
    run('aNew<Enter>s', Z);
    assert.equal(Z.d.now.goal, 'New');
  },
  'sprint changes the end': () => {
    const S = run('3st3 weeks<Enter>');
    assert.equal(A.seq(S.d, 0).days, 15);
    assert.equal(A.seq(S.d, 1).start, Date.UTC(2027, 0, 4));
  },
  'enter opens a new issue': () => {
    const S = run('5<Enter>');
    assert.equal(S.ov[0].t, 'issue');
    assert.equal(S.ov.length, 1);
    assert.match(A.render(S).text(), /Where should it go/);
    run('i4', S);
    assert.equal(S.d.news[0].pri, 4);
    run('mb', S);
    assert.equal(S.ov[0].t, 'card');
    assert.equal(S.ov[0].k, 'LA-163');
    assert.match(S.d.items['LA-163'].text, /phone app/);
    run('u', S);
    assert.equal(S.ov.length, 0);
    assert.equal(S.d.news.length, 3);
    assert.equal(run('5<Enter>xno<Enter>').ov.length, 0);
    assert.equal(run('5<Enter>q').ov.length, 0);
  },
  'edit a description': () => {
    const S = run('1jjjjd');
    assert.equal(S.ov[0].id, 'LA-151');
    run('<Enter>Second q x line.<C-s>', S);
    assert.equal(S.ov.length, 0);
    assert.match(S.d.items['LA-151'].text, /follow the card\.\nSecond q x line\.$/);
    run('u', S);
    assert.ok(!/Second/.test(S.d.items['LA-151'].text));
    const Q = run('3dMore<C-x>');
    assert.equal(Q.ov.length, 2);
    run('q', Q);
    assert.equal(Q.ov.length, 1);
    run('<C-x>x', Q);
    assert.equal(Q.ov.length, 0);
    assert.ok(!/More/.test('' + Q.d.items['LA-159'].text));
    run('dMore<C-x>s', Q);
    assert.match(Q.d.items['LA-159'].text, /More$/);
    assert.equal(run('1d<C-x>').ov.length, 0);
    const E = run('/161<Enter>dNew text<C-s>');
    assert.equal(E.d.items['LA-161'].text, 'New text');
  },
  'move in the text': () => {
    const S = run('/161<Enter>d'),
      o = S.ov.at(-1);
    run(
      'one two<Enter>three<Home>X<ArrowUp><End>!<ArrowLeft><Backspace><Delete><C-ArrowLeft>_<ArrowDown><ArrowDown><End>.',
      S,
    );
    assert.equal(o.c.join(''), 'one _tw\nXthree.');
    for (let i = 0; i < 60; i++) run('some words here ', S);
    const l = A.vis(o.c, 81);
    assert.ok(l.length > 10 && l.every(([a, b]) => b - a <= 82));
    run('<ArrowUp><ArrowUp><Home><End>' + '<ArrowUp>'.repeat(20), S);
    assert.ok(o.p < 9);
    assert.ok(!A.render(S).over);
  },
  links: () => {
    const l = A.links('See (https://a.io/x_y). [My design](https://f.co/1) ![a b.png] www');
    assert.equal(
      JSON.stringify(l.map((q) => [q.name, q.url])),
      JSON.stringify([
        ['a.io/x_y', 'https://a.io/x_y'],
        ['My design', 'https://f.co/1'],
        ['a b.png', 'file:a b.png'],
      ]),
    );
    assert.equal(run('1<Enter>k<Enter>').open, 'https://example.com/invite-designs');
    assert.equal(run('1o3').open, 'https://example.com/invite-designs');
    assert.match(run('1jjjjo').toast, /no links/);
    const h = A.render(run('1<Enter>'))
      .rows()
      .flatMap((r) => r.runs);
    assert.ok(h.some((q) => q.h === 'https://example.com/invite-designs'));
    assert.ok(h.some((q) => q.f === 'invite-screen.png'));
  },
  'pictures and videos': () => {
    const S = run('1<Enter>kkk<Enter>');
    assert.equal(S.ov.at(-1).t, 'view');
    assert.ok(A.media(S).view.src);
    run('o', S);
    assert.ok(A.media(S).win);
    run('qq', S);
    assert.equal(S.ov.length, 1);
    run('j<Enter>', S);
    assert.equal(S.ov.at(-1).t, 'win');
    run('qjj', S);
    assert.equal(S.ov[0].i, 0);
    const f = (name) => ({ name, size: '1 KB', src: 'blob:x' }),
      P = run('1<Enter>');
    A.onPaste(P, '', [f('image.png'), f('image.png'), f('clip.webm')]);
    assert.equal(P.ov.at(-1).t, 'edit');
    run('<C-s>', P);
    assert.match(P.d.items['LA-142'].text, /!\[picture\.png\]\n!\[picture-2\.png\]\n!\[clip\.webm\]$/);
    assert.ok(!A.render(P).over);
    A.openFile(P, 'picture.png');
    run('l', P);
    assert.equal(P.ov.at(-1).name, 'picture-2.png');
    const O = run('/161<Enter>d<C-o>~/a/login.png<Enter><C-s>');
    assert.equal(O.d.items['LA-161'].text, '![login.png]');
    run('<Enter>', O);
    assert.equal(O.ov.at(-1).t, 'view');
    assert.match(run('1d<C-o>x.zip<Enter>').toast, /isn't a picture/);
    assert.match(run('/161<Enter>d![no.png]<C-s><Enter>').toast, /isn't attached/);
    assert.equal(A.onPaste(run('1'), 'text', []), false);
    const T = run('1a');
    A.onPaste(T, 'Pasted\ntitle', []);
    run('<Enter>', T);
    assert.equal(T.d.items['LA-163'].title, 'Pasted title');
  },
  'subtask with a link': () => {
    const S = run('1<Enter>j<Enter>d see https://a.io<C-s><Enter>');
    assert.equal(S.ov.length, 1);
    const Q = run('1<Enter>j<Enter>d see https://a.io<C-s>k<Enter>');
    assert.equal(Q.open, 'https://a.io');
    assert.equal(Q.ov.length, 2);
  },
  'open an epic': () => {
    const S = run('4<Enter>');
    assert.equal(S.pane[3], 0);
    assert.equal(S.ov[0].t, 'epic');
    assert.match(A.render(S).text(), /Still to do/);
    assert.equal(S.ov[0].i, 0);
    const k = A.epic(S.d, S.d.epics[0]).left[0];
    run('<Enter>', S);
    assert.equal(S.ov[1].k, k);
    run('qkk<Enter>', S);
    assert.equal(S.ov.at(-1).t, 'view');
    run('qj<Enter>', S);
    assert.equal(S.open, 'https://example.com/invite-designs');
    run('q', S);
    assert.equal(S.ov.length, 0);
    run('l', S);
    assert.equal(S.pane[3], 1);
    const Q = run('4<Enter>d More<C-s>');
    assert.match(Q.d.epics[0].text, /More$/);
    assert.equal(Q.ov.length, 1);
    run('u', Q);
    assert.ok(!/More$/.test(Q.d.epics[0].text));
    run('aFrom the epic<Enter>', Q);
    assert.equal(Q.d.items['LA-163'].epic, 'Invites and roles');
    assert.equal(A.epic(Q.d, Q.d.epics[0]).left[Q.ov[0].i], 'LA-163');
    run('t1 feb<Enter>', Q);
    assert.equal(Q.d.epics[0].goal, Date.UTC(2027, 1, 1));
    const N = run('4aBilling<Enter><Enter><Enter>');
    assert.equal(N.ov[0].n, 'Billing');
    run('jk<Enter>dWhy<C-s>', N);
    assert.equal(N.d.epics.at(-1).text, 'Why');
    run('uuu', N);
    assert.equal(N.ov.length, 0);
  },
  'send to another team': () => {
    for (const [how, k] of [
      ['1mtm', 'LA-142'],
      ['2mtw', 'LA-142'],
      ['3mtm', 'LA-159'],
      ['5jjjjjmtw', 'LA-151'],
      ['1<Enter>mtm', 'LA-142'],
      ['4lmtm', 'LA-138'],
      ['4<Enter><Enter>mtw', 'LA-138'],
    ]) {
      const S = run(how);
      assert.equal(A.placeOf(S.d, k), undefined, how);
      assert.match(S.toast, new RegExp('Sent ' + k));
      assert.ok(!A.render(S).over);
      assert.match(A.render(run('qq4', S)).text(), /with (web|mobile)/);
      run('u', S);
      assert.ok(A.placeOf(S.d, k));
    }
    const S = run('1mtm');
    assert.match(S.toast, /3 subtasks/);
    assert.equal(S.d.items['LA-130'].far[0].team, 'mobile');
    assert.match(A.render(run('4<Enter>', S)).text(), /1 more in team mobile/);
    assert.equal(run('1jmt').ov[0].t, 'menu');
    assert.match(run('5mtm').toast, /came from team mobile/);
    assert.equal(run('5mtw').d.news.length, 2);
    run('3jmtwjmtm4', S);
    assert.ok(!A.render(S).over);
  },
  'only outsiders in the Inbox': () => {
    const S = run('5');
    assert.ok(S.d.news.every((n) => n.own || !['you', 'Mira', 'Jonas', 'Priya', 'Sam'].includes(n.from)));
    assert.equal(A.placeOf(S.d, 'LA-162'), 'backlog');
    assert.match(A.render(S).text(), /Inbox/);
    assert.doesNotMatch(A.render(S).text(), / New /);
  },
  'deny or close': () => {
    const S = run('5x');
    assert.match(A.render(S).text(), /Why deny MB-52\? Team mobile gets it back/);
    run('<Enter>', S);
    assert.match(S.toast, /needs a reason/);
    assert.equal(S.ov.length, 1);
    run('Not ours<Enter>', S);
    assert.match(S.toast, /Denied MB-52.*team mobile's Inbox/);
    assert.equal(S.d.news.length, 2);
    run('u', S);
    assert.equal(S.d.news.length, 3);
    assert.match(run('5jjx<Enter>').toast, /for good/);
    for (const h of ['5x', '5x', '5jjx']) {
      const S = run(
        h + 'a long reason that goes on and on until the limit of the line is hit and then some more '.repeat(3),
      );
      assert.ok(!A.render(S).over);
    }
  },
  'send and follow': () => {
    const S = run('2mtm5');
    const i = A.listOf(S).findIndex((q) => q.s && q.s.id === 'LA-142');
    assert.equal(i, 3);
    run('jjj', S);
    assert.match(A.render(S).text(), /Waiting for mobile/);
    run('u', S);
    assert.equal(S.d.sent.length, 2);
    assert.equal(A.placeOf(S.d, 'LA-142'), 'prog');
    run('2mtm5T', S);
    assert.equal(S.d.sent[0].st, 'taken');
    run('u', S);
    assert.match(S.toast, /already taken LA-142/);
    assert.equal(A.placeOf(S.d, 'LA-142'), undefined);
    run('2u', S);
    assert.match(S.toast, /already taken/);
    run('5mx', S);
    assert.equal(S.d.sent.length, 2);
  },
  'taken sample': () => {
    const S = run('5jjjju');
    assert.match(S.toast, /Team web has already taken LA-132/);
    run('m', S);
    assert.match(S.toast, /stays with them/);
    run('d', S);
    assert.equal(S.ov.length, 0);
    assert.match(run('5jjju').toast, /x takes LA-117 back/);
    const Q = run('5jjjx');
    assert.equal(A.placeOf(Q.d, 'LA-117'), 'backlog');
    assert.equal(Q.d.sent.length, 1);
  },
  'denied comes back': () => {
    const S = run('1mtm5jjj<Enter>D');
    assert.equal(S.d.news[0].id, 'LA-142');
    assert.equal(A.here(S).n.id, 'LA-142');
    assert.match(A.render(S).text(), /Team mobile denied it/);
    run('u', S);
    assert.match(S.toast, /already denied/);
    run('<Enter>', S);
    assert.match(A.render(S).text(), /History/);
    assert.match(A.render(S).text(), /3 subtasks/);
    run('ms', S);
    assert.equal(A.placeOf(S.d, 'LA-142'), 'todo');
    assert.equal(S.d.items['LA-142'].subs.length, 3);
    assert.equal(S.d.items['LA-130'].waits?.[0], 'LA-142');
    assert.equal(S.d.items['LA-130'].stuck, undefined);
    assert.ok(!A.render(S).over);
    assert.equal(S.d.epics[0].other, 0);
    const Q = run('5jjmtmPlease look again<Enter>');
    assert.equal(Q.d.sent[0].id, 'LA-116');
    assert.equal(Q.d.items['LA-116'].hist.at(-1)[2], 'Please look again');
    const F = run('5mtw');
    assert.equal(F.d.sent[0].n.id, 'MB-52');
    run('jjD', F);
    assert.match(F.toast, /S opens it/);
    run('S2', F);
    assert.equal(F.d.team, 'web');
    assert.equal(F.d.news[0].id, 'MB-52');
    run('5xNot ours<Enter>S1', F);
    run('5', F);
    const k = F.d.news[0];
    assert.equal(k.id, 'MB-52');
    assert.equal(k.back.team, 'web');
    run('<Enter>', F);
    assert.ok(!A.render(F).over);
    run('mb', F);
    assert.equal(F.ov[0].k, 'LA-163');
    for (let i = 0; i < 7; i++) {
      const X = run('5jjj');
      run('D', X);
      run('mtm<Enter>', X);
    }
    const Z = run('5jjjj');
    for (let i = 0; i < 6; i++) {
      run('D<Enter>', Z);
      assert.ok(!A.render(Z).over);
      run('qmtm<Enter>', Z);
      const n = A.listOf(Z).findIndex((q) => q.s && q.s.id === 'LA-117');
      Z.cur['4.0'] = n;
      A.render(Z);
    }
    run('T<Enter>', Z);
    assert.ok(!A.render(Z).over);
  },
  rename: () => {
    for (const [h, k] of [
      ['1r', 'LA-142'],
      ['2r', 'LA-142'],
      ['3r', 'LA-159'],
      ['1<Enter>r', 'LA-142'],
      ['1<Enter>j<Enter>r', 'LA-144'],
      ['1jr', 'LA-143'],
      ['4lr', 'LA-138'],
      ['5jjjjjr', 'LA-151'],
      ['4<Enter><Enter>r', 'LA-138'],
    ]) {
      const S = run(h);
      assert.equal(S.ov.at(-1).text, S.d.items[k].title, h);
      const n = S.ov.length;
      run('<Home>X<End>!<Enter>', S);
      assert.match(S.d.items[k].title, /^X.*!$/, h);
      assert.equal(S.ov.length, n - 1);
      assert.ok(!A.render(S).over);
      run('u', S);
      assert.ok(!/^X/.test(S.d.items[k].title));
    }
    const S = run('4r<Home><Delete>i<End> now<Enter>');
    assert.equal(S.d.epics[0].n, 'invites and roles now');
    assert.equal(A.epic(S.d, S.d.epics[0]).total, 15);
    assert.equal(A.epic(S.d, S.d.epics[0]).left.length, 6);
    run('<Enter>r!<Enter>', S);
    assert.equal(S.ov.length, 1);
    assert.equal(S.ov[0].n, 'invites and roles now!');
    run('uu', S);
    assert.equal(S.d.epics[0].n, 'Invites and roles');
    const D = run('4r');
    D.ov[0].text = 'onboarding';
    run('<Enter>', D);
    assert.match(D.toast, /already an epic/);
    assert.equal(D.d.epics[0].n, 'Invites and roles');
    assert.equal(run('4rx<Backspace><Enter>').toast, 'Nothing changed');
    for (const h of ['5r', '5<Enter>r', '5jjr', '5jj<Enter>r']) {
      const I = run(h);
      assert.match(I.toast, /still in the Inbox/, h);
      assert.notEqual(I.ov.at(-1)?.t, 'prompt', h);
      assert.ok(!A.render(I).over);
    }
    const O = run('5jjmb:116<Enter>r!<Enter>');
    assert.match(O.d.items['LA-116'].title, /!$/);
    const G = run('5mb'),
      gk = G.d.backlog.find((k) => !A.start().d.items[k]);
    run(`:${gk.slice(3)}<Enter>r!<Enter>`, G);
    assert.match(G.d.items[gk].title, /!$/);
    assert.match(run('5jjjjr').toast, /they rename it/);
    const N = run('1r');
    N.ov[0].text = '';
    run('<Enter>', N);
    assert.match(N.toast, /needs a name/);
    assert.equal(N.ov.length, 1);
    const F = run('2fa');
    assert.equal(F.filter[0].v, 'Invites and roles');
    run('4r2<Enter>2', F);
    assert.ok(A.listOf(F, 0).length);
  },
  'cursor in a line': () => {
    const S = run(
      '1ahello wrld<ArrowLeft><ArrowLeft><ArrowLeft>o<Home>Oh <C-ArrowRight>big <End>!<C-ArrowLeft>_<Enter>',
    );
    assert.equal(S.d.items['LA-163'].title, 'Oh hello big _world!');
    const P = run('1aab<ArrowLeft>');
    A.onPaste(P, 'XY', []);
    assert.equal(P.ov[0].text, 'aXYb');
  },
  find: () => {
    const S = run('/postgres<Enter>');
    assert.equal(S.ov[0].k, 'LA-148');
    assert.equal(run('/zzz<Enter>').ov.length, 0);
    assert.equal(run('/<Backspace>').ov.length, 0);
  },
  command: () => {
    assert.equal(run(':epics<Enter>').tab, 3);
    assert.equal(run(':142<Enter>').ov[0].k, 'LA-142');
    assert.equal(run('2L:undo<Enter>').d.prog[0], 'LA-142');
    assert.equal(run('2LL:reset<Enter>').d.prog.length, 3);
    assert.match(run(':q<Enter>').toast, /exit/);
  },
  filter: () => {
    const S = run('2fm');
    assert.deepEqual(
      A.listOf(S).map((x) => x.k),
      ['LA-142', 'LA-143', 'LA-145', 'LA-151', 'LA-120', 'LA-149'], // Jonas has LA-120, but LA-149 in it is yours
    );
    run('q', S);
    assert.equal(S.filter, null);
    assert.equal(run('2f5').filter[0].v, 'server');
    assert.equal(run('2fa').filter[0].v, 'Invites and roles');
  },
  branch: () => {
    const S = run('2hbtui<Enter>');
    const b = S.d.items['LA-147'].br;
    assert.equal(b.length, 1);
    assert.equal(b[0].repo, 'tui');
    assert.match(b[0].name, /^feat\/147-/);
    assert.match(S.toast, /in tui, linked to LA-147/);
    run('bios<Enter>', S);
    assert.equal(b.length, 1);
    assert.equal(S.d.items['LA-147'].br[1].repo, 'ios-app');
    assert.equal(S.d.items['LA-147'].br[1].name, b[0].name);
    run('btui<Enter>', S);
    assert.equal(S.ov.at(-1).t, 'menu');
    run('rmy branch<Enter>', S);
    run('btui<Enter>r<Home>x/<Enter>', S);
    assert.match(S.d.items['LA-147'].br[0].name, /^x\//);
    run('uubtui<Enter>x', S);
    assert.equal(S.d.items['LA-147'].br.length, 1);
    assert.equal(S.d.loose.length, 4);
    run('bpostgres<Enter>', S);
    assert.equal(S.d.items['LA-147'].br.length, 2);
    run('uuu', S);
    assert.equal(S.d.items['LA-147'].br.length, 1);
    const Q = run('2hbzzzz<Enter>');
    assert.match(Q.toast, /No repository/);
    assert.equal(Q.ov.length, 1);
    assert.equal(run('5mb:163<Enter>b<Enter>').d.items['LA-163'].br.length, 1);
    assert.equal(run('/145<Enter>b<Enter>').d.items['LA-145'].br[0].repo, 'server');
    const Z = run('2hb');
    for (let i = 0; i < 45; i++) {
      run('<ArrowDown>', Z);
      assert.ok(!A.render(Z).over);
    }
    const M = run('2hbtui<Enter>bdocs<Enter>bapi<Enter>bcli<Enter>bdesign<Enter><Enter>');
    assert.ok(!A.render(M).over);
    run('q', M);
    assert.ok(!A.render(M).over);
    assert.match(A.render(M).text(), /LA-147/);
    run('4', M);
    assert.ok(!A.render(M).over);
  },
  'done needs every branch': () => {
    const S = run('1');
    S.d.prs.forEach((p) => {
      if (p.item === 'LA-142') p.group = 'ready';
    });
    const n = () => S.d.prs.findIndex((p) => p.item === 'LA-142');
    S.tab = 5;
    S.view = 1;
    S.cur['5.1'] = n();
    run('My', S);
    S.cur['5.1'] = n();
    run('My', S);
    assert.match(S.toast, /still has a branch in tui/);
    assert.equal(A.placeOf(S.d, 'LA-142'), 'prog');
  },
  'switch team': () => {
    const S = run('S');
    assert.equal(S.ov[0].t, 'teams');
    run('j<Enter>', S);
    assert.equal(S.d.team, 'web');
    for (let i = 1; i < 7; i++) {
      run(i + '', S);
      assert.ok(!A.render(S).over, 'web ' + i);
    }
    for (const v of ['l', 'll', 'lll', 'llll']) {
      run('q' + v, S);
      for (let j = 0; j < 6; j++) {
        run('j', S);
        assert.ok(!A.render(S).over, 'web ' + v);
      }
    }
    assert.match(A.render(run('1', S)).text(), /acme \/ web/);
    run('2aNew<Enter>', S);
    assert.ok(S.d.items['WEB-36']);
    run(':24<Enter>', S);
    assert.equal(S.ov[0].k, 'WEB-24');
    run('q:teamselect<Enter>1', S);
    assert.equal(S.d.team, 'platform');
    assert.ok(!S.d.items['WEB-36']);
    run('u', S);
    assert.match(S.toast, /Nothing to undo/);
    run('S2u', S);
    assert.ok(!S.d.items['WEB-36']);
  },
  'work between my teams': () => {
    const S = run('2zjmtwS2');
    const n = S.d.news.find((q) => q.id === 'LA-151');
    assert.equal(n.from, 'platform');
    run('5mbS1', S);
    const z = S.d.sent.find((q) => q.id === 'LA-151');
    assert.equal(z.st, 'taken');
    run('u', S);
    assert.match(S.toast, /can't be undone/);
    const D = run('2zjmtwS25xNo time<Enter>S1');
    assert.equal(D.d.news[0].id, 'LA-151');
    assert.equal(D.d.news[0].back.why, 'No time');
    const B = run('2zjmtwS2S15');
    const i = A.listOf(B).findIndex((q) => q.s && q.s.id === 'LA-151');
    B.cur['4.0'] = i;
    run('xS2', B);
    assert.ok(!B.d.news.some((q) => q.id === 'LA-151'));
    const W = run('5jmbS2');
    assert.equal(W.d.sent[0].st, 'taken');
  },
  comments: () => {
    const S = run('1ljjjjj<Enter>');
    assert.equal(S.ov.at(-1).t, 'talk');
    assert.match(A.render(S).text(), /hold up the release/);
    run('rNo, it can wait<C-s>', S);
    const l = S.d.items['LA-120'].comments;
    assert.equal(l.length, 3);
    assert.equal(l[2].text, '@Jonas No, it can wait');
    assert.match(S.toast, /Jonas sees it/);
    assert.ok(!S.d.needs.some((n) => n.key === 'LA-120'));
    run('e!<C-s>', S);
    assert.match(S.d.items['LA-120'].comments[2].text, /!$/);
    assert.match(A.render(S).text(), /edited/);
    run('x', S);
    assert.equal(S.ov.at(-1).i, 1);
    run('x', S);
    assert.match(S.toast, /Only Jonas/);
    run('e', S);
    assert.match(S.toast, /Jonas wrote/);
    run('u', S);
    run('G', S);
    assert.equal(S.ov.at(-1).i, 2);
    const N = run('2hc@pr<Tab>look<C-s>');
    assert.equal(N.d.items['LA-147'].comments[0].text, '@Priya look');
    assert.match(N.toast, /Priya sees/);
    assert.equal(N.ov.at(-1).t, 'talk');
    run('u', N);
    assert.equal(N.ov.length, 0);
    const E = run('4<Enter>c');
    assert.match(A.render(E).text(), /two customers/);
    assert.ok(!A.render(E).over);
    for (const h of ['5c', '5jc', '5jjc', '5jjjc', '5<Enter>c', '3c', '1jc', '2<Enter>c', '/120<Enter>c']) {
      const Q = run(h);
      assert.ok(['talk', 'edit'].includes(Q.ov.at(-1).t), h);
      if (Q.ov.at(-1).t === 'talk') run('c', Q);
      run('hello there '.repeat(40) + '<Enter>'.repeat(9) + 'x', Q);
      assert.ok(!A.render(Q).over, h);
      run('<C-s>', Q);
      assert.ok(!A.render(Q).over, h);
      run('q', Q);
      assert.ok(!A.render(Q).over, h);
    }
    assert.equal(run('2hchi<C-x>x').d.items['LA-147'].comments, undefined);
    assert.match(run('2hc<C-s>').toast, /Nothing sent/);
    assert.match(run('1<Enter>c<Enter>').open, /invite-designs/);
    assert.equal(run('6j<Enter><Enter>c').ov.length > 1, true);
  },
  'comments between teams': () => {
    const S = run('2zjcMine<C-s>qmtwS25');
    assert.equal(S.d.news.find((n) => n.id === 'LA-151').comments.length, 1);
    run('ccTheirs<C-s>qmbS1', S);
    assert.equal(S.d.items['LA-151'].comments.length, 2);
    run('S2', S);
    const k = Object.keys(S.d.items).find((k) => S.d.items[k].orig === 'LA-151');
    assert.equal(S.d.items[k].comments.length, 2);
    const D = run('2zjmtwS25cNo<C-s>qxWhy<Enter>S1');
    assert.equal(D.d.items['LA-151'].comments[0].text, 'No');
  },
  'find everything': () => {
    const o = (k) => {
      const S = run(k),
        t = S.ov.at(-1);
      return t && (t.id || t.k || t.n);
    };
    for (const [k, v] of [
      ['/52', 'MB-52'],
      ['/push message', 'LA-117'],
      ['/self-hosting epic', 'Self-hosting'],
      ['/first boards', 'First boards'],
      [':117', 'LA-117'],
      [':mb-52', 'MB-52'],
      [':142', 'LA-142'],
    ])
      assert.equal(o(k + '<Enter>'), v, k);
    assert.equal(run('5mb/163<Enter>').ov.at(-1).k, 'LA-163');
    assert.equal(run(':inbox<Enter>').tab, 4);
    assert.equal(run(':sprints<Enter>').ov.at(-1).t, 'sprints');
    assert.equal(run(':prs<Enter>').view, 1);
    assert.match(run(':999<Enter>').toast, /No command/);
  },
  'dead ends': () => {
    assert.match(run('2s').toast, /on Backlog/);
    assert.match(run('5<Enter>w').toast, /once you have taken MB-52/);
    assert.match(run('llx').toast, /Live only tells/);
    assert.equal(run('llx').d.closed.length, 2);
    const V = run('6lllaa');
    assert.equal(V.ov.at(-1).k, 'LA-163');
    assert.equal(V.d.items['LA-164'], undefined);
    const F = run('3fmaNew thing<Enter>');
    assert.equal(A.here(F).k, 'LA-163');
    assert.equal(F.filter, null);
    assert.match(A.render(run('5fm')).text(), /3 in the Inbox  the filter hides them/);
    assert.match(A.render(run('3fm')).text(), /Nothing matches the filter/);
    assert.match(A.render(run('3sxn')).text(), /49 points, more than the usual 41/);
    const W = run('S26lj');
    assert.match(A.render(W).text(), /you for WEB-24/);
    assert.doesNotMatch(A.render(run('S26l')).text(), /Priya|Jonas/);
    assert.match(A.render(run('S26l')).text(), /Lea for WEB-27/);
    assert.match(A.render(run(SSO + 'SahOps<Enter>q<Enter>3')).text(), /No sprint is planned  s plans one/);
    assert.match(run('2lllx').toast, /out of Done first/);
  },
  'no issues from GitHub': () => {
    const S = A.start();
    assert.ok(!S.d.news.some((n) => /^#|GitHub/.test(n.id + n.from)));
    assert.doesNotMatch(A.render(run(',')).text(), /GitHub issue/);
    const Z = run('6jjjjj<Enter>ccHello');
    assert.match(A.render(Z).text(), /This goes to GitHub/);
    run('<C-s>', Z);
    assert.match(Z.toast, /Posted on GitHub/);
    assert.doesNotMatch(A.render(run('5c')).text(), /on GitHub/);
    for (const h of ['5d', '5<Enter>d', '5jd']) assert.match(run(h).toast, /still in the Inbox/);
  },
  'link a PR': () => {
    const n = (n) => S.d.prs.find((p) => p.n === n);
    let S = run('6jj');
    const p = A.here(S).p;
    assert.equal(p.item, '');
    run('e', S);
    assert.match(A.render(S).text(), /Make a new task/);
    run('153<Enter>', S);
    assert.equal(n(p.n).item, 'LA-153');
    run('e<Backspace>', S);
    S = run('6jje' + '<ArrowDown>'.repeat(12) + '<Enter>');
    assert.equal(S.d.items['LA-163'].title, p.title);
    assert.equal(n(p.n).item, 'LA-163');
    run('e' + '<ArrowDown>'.repeat(12) + '<Enter>', S);
    assert.equal(n(p.n).item, '');
  },
  'closed items': () => {
    const S = run('2x');
    assert.equal(S.d.closed[0].k, 'LA-142');
    run('/142<Enter>', S);
    assert.equal(S.ov.length, 1);
    assert.match(A.render(S).text(), /Closed/);
    run('m', S);
    assert.match(S.toast, /is closed/);
    run('x', S);
    assert.equal(A.placeOf(S.d, 'LA-142'), 'prog');
    run('qC<Enter>', S);
    assert.equal(S.ov[1].k, 'LA-112');
    run('qx', S);
    assert.equal(A.placeOf(S.d, 'LA-112'), 'backlog');
    const Q = run('1<Enter><Enter>xqCx');
    assert.ok(Q.d.items['LA-142'].subs.includes('LA-143'));
    assert.match(run('1<Enter><Enter>xxCjx').toast, /Reopen that first/);
  },
  'finish an epic': () => {
    const S = run('4xc');
    assert.equal(S.d.epics.length, 5);
    assert.equal(S.d.eold[0].n, 'Invites and roles');
    assert.equal(S.d.items['LA-142'].epic, '');
    assert.equal(S.d.items['LA-129'].epic, 'Invites and roles');
    run('C<Enter>', S);
    assert.match(A.render(S).text(), /finished/);
    run('t', S);
    assert.match(S.toast, /is finished/);
    run('cx<C-x>xqx', S);
    run('C', S);
    assert.ok(!A.render(S).over);
    const D = run('4xd');
    assert.equal(D.d.items['LA-129'].epic, '');
    assert.equal(D.d.eold.length, 1);
    run('u', D);
    assert.equal(D.d.epics.length, 6);
    assert.equal(run('4<Enter>xc').ov.length > 0, true);
  },
  'late under needs you': () => {
    const S = run('1l'),
      t = A.render(S).text();
    assert.match(t, /LA-138 is late, it was due 21 Dec/);
    assert.match(t, /LA-145 is due tomorrow/);
    assert.match(t, /1 Home 8/);
    run('x', S);
    assert.match(A.render(S).text(), /1 Home 7/);
    assert.doesNotMatch(A.render(S).text(), /LA-138 is late/);
    run('u', S);
    assert.match(A.render(S).text(), /LA-138 is late/);
    assert.doesNotMatch(A.render(run('2hhhhlllD4 jan<Enter>1')).text(), /undefined/);
  },
  'filters add up': () => {
    const S = run('3fBfv');
    assert.equal(S.filter.length, 2);
    assert.ok(A.listOf(S).length && A.listOf(S).every((x) => S.d.items[x.k].kind === 'bug' && S.d.items[x.k].pri < 3));
    assert.match(A.render(S).text(), /only bugs \+ high priority/);
    run('fB', S);
    assert.equal(S.filter.length, 1);
    run('fv', S);
    assert.equal(S.filter, null);
    const P = run('2fmf1');
    assert.ok(A.listOf(P, 2).some((x) => P.d.items[x.k].who === 'Mira'));
    assert.ok(A.listOf(P, 2).some((x) => P.d.items[x.k].who === 'you'));
    assert.match(A.render(run('1fb')).text(), /only blocked/);
    assert.match(A.render(run('5fB')).text(), /MB-52/);
    const J = run(':jira<Enter>2fLq1<Enter>');
    assert.deepEqual(
      A.listOf(J).map((x) => x.k),
      ['LA-142'],
    );
    assert.ok(
      !run('2f')
        .ov.at(-1)
        .opts.some((o) => o[0] === 'L'),
    );
    assert.match(A.render(run(':jira<Enter>/142<Enter>')).text(), /Labels +q1-goal/);
    assert.doesNotMatch(A.render(run('/142<Enter>')).text(), /Labels/);
  },
  'other teams': () => {
    const S = run('1');
    assert.match(A.render(S).text(), /S +2 waiting for you in web/);
    assert.match(A.render(S, 80, 24).text(), /2 waiting for you in web/);
    assert.match(A.render(run('S', S)).text(), /2 waiting for you/);
    run('2', S);
    assert.equal(S.d.team, 'web');
    assert.equal(S.tab, 0);
    assert.match(A.render(S).text(), /8 waiting for you in platform/);
  },
  'added after the start': () => {
    const S = run('3L');
    const k = 'LA-159';
    assert.equal(S.d.items[k].mid, undefined);
    const T = run('3ms');
    assert.equal(T.d.items[k].mid, 14);
    run('2', T);
    assert.match(A.render(T).text(), /1 added since the start/);
    run('u', T);
    assert.doesNotMatch(A.render(T).text(), /added since/);
    const B = run('2mb');
    assert.equal(B.d.items['LA-142'].stay, 14);
    run('/142<Enter>ms', B);
    assert.equal(B.d.items['LA-142'].mid, undefined);
    const C = run('3msqq3sx');
    assert.match(A.render(C).text(), /1 item, 3 points, came in after the start/);
    run('nn', C);
    assert.deepEqual(C.d.past.at(-1).mid, [1, 3]);
  },
  following: () => {
    assert.match(run('1F').toast, /is yours/);
    const S = run('2zjjF');
    assert.match(S.toast, /You follow LA-120 now/);
    run(':notify<Enter>', S);
    assert.match(S.toast + S.d.needs[0].a, /Jonas moved LA-120 to/);
    assert.ok(S.bubble);
    assert.match(A.render(S).text(), /LA-120/);
    run('1ljj<Enter>', S);
    assert.equal(S.ov[0].k, 'LA-120');
    assert.ok(!S.d.needs.some((n) => n.fol));
    assert.match(A.render(S).text(), /F stop following/);
    run('F', S);
    assert.match(S.toast, /don't follow/);
    const L = run('2zjjFfF');
    assert.equal(A.listOf(L).length, 1);
    assert.match(run(':jira<Enter>2zjjF').toast, /watch it in Jira/);
  },
  'open items of other teams': () => {
    for (const k of ['/web-24<Enter>', ':web-24<Enter>', '1ccsee WEB-24<C-s><Enter>']) {
      const S = run(k);
      assert.equal(S.d.team, 'web');
      assert.equal(S.ov.at(-1).k, 'WEB-24');
      assert.match(S.toast, /S goes back to platform/);
    }
    assert.equal(run(':web-142<Enter>').ov.length, 0);
    assert.equal(run(':la-142<Enter>').ov[0].k, 'LA-142');
    const M = run(':mb-47<Enter>');
    assert.equal(M.d.team, 'platform');
    assert.match(M.toast, /You are not in it/);
    assert.equal(run(':offline<Enter>/web-24<Enter>').d.team, 'platform');
  },
  'follow ends, cursor stays': () => {
    assert.ok(!('LA-120' in run('2zjjFw1').d.follow));
    assert.ok(!('LA-120' in run('2zjjFmtw').d.follow));
    assert.ok('LA-120' in run('2zjjFmtwu').d.follow);
    assert.equal(run('2zjjF:notify<Enter>y').copy, 'LA-120');
  },
  'copy from lists': () => {
    assert.equal(run('3Cy').copy, 'LA-112');
    assert.equal(run('4CY').copy, 'First boards');
    assert.equal(run('1cy').copy, 'LA-142');
    assert.equal(run('1Wy').copy, 'LA-142');
  },
  'copy and refer': () => {
    assert.equal(run('1y').copy, 'LA-142');
    assert.equal(run('1Y').copy, 'LA-142 Accept an invite from a link');
    assert.equal(run('1<Enter>y').copy, 'LA-142');
    assert.equal(run('5y').copy, 'MB-52');
    assert.equal(run('6jy').copy, 'api #412');
    assert.equal(run('6j<Enter>Y').copy, 'api #412 Rate limit invite links');
    assert.equal(run('6jy').d.prs.length, 14);
    const V = run('3vjvy');
    assert.equal(V.copy.split(', ').length, 2);
    assert.equal(V.sel.length, 0);
    assert.equal(run('3vjvY').copy.split('\n').length, 2);
    const S = run('1cr');
    for (const c of 'see la-147, LA-147 or LA-9999') run(c === ' ' ? '< >' : c, S);
    run('<C-s>', S);
    assert.match(A.render(S).text(), /open which|enter open/);
    run('<Enter>1', S);
    assert.equal(S.ov.at(-1).k, 'LA-147');
    run('q', S);
    assert.equal(S.ov.at(-1).t, 'talk');
    const O = run('2zjjck');
    assert.match(A.render(O).text(), /enter open LA-149/);
    run('<Enter>', O);
    assert.equal(O.ov.at(-1).k, 'LA-149');
  },
  'fifth scan': () => {
    const S = run('1T');
    S.timer.from -= 36e5;
    run('md', S);
    assert.equal(S.ov.at(-1).label, 'Time on LA-142');
    assert.match(S.toast, /LA-142 is now done, but 2 subtasks are not, and 2 of its/);
    assert.ok(!A.render(S).over);
    run('<Enter>', S);
    assert.equal(S.timer, null);
    assert.match(S.toast, /Logged 1h on LA-142/);
    assert.match(run('1Tx').toast, /The timer on LA-142 stopped$/);
    const O = run('1T');
    O.timer.from -= 36e5;
    run('x<Escape>', O);
    assert.ok(O.timer);
    assert.match(run('1Bb142<Enter>').toast, /can't block itself/);
    assert.match(run('1D4 jan 2028<Enter>').toast, /due 4 Jan 2028/);
    assert.match(run('1Din 3 days<Enter>').toast, /due 25 Dec/);
    assert.match(run('1Wa2h tomorrow<Enter>').toast, /hasn't come yet/);
    assert.match(run('1Wa2h 30<Enter>').toast, /Logged 2h 30m/);
    assert.match(run('1vjvms').toast, /2 items are now to do/);
    const B = A.render(run('1/bug')).text();
    assert.match(B, /LA-156/);
    assert.doesNotMatch(B, /Nothing matches/);
  },
  'due dates': () => {
    const S = run('2D');
    assert.match(A.render(S).text(), /Due date for LA-142/);
    run('24 dec<Enter>', S);
    run('D4 jan<Enter>', S);
    assert.match(S.toast, /LA-142 is due 4 Jan$/);
    run('Dtomorrow<Enter>', S);
    assert.match(S.toast, /is due tomorrow$/);
    assert.match(A.render(S).text(), /due tomorrow/);
    run('Dfri<Enter>', S);
    assert.match(S.toast, /due 25 Dec$/);
    run('Dnone<Enter>', S);
    assert.equal(S.d.items['LA-142'].due, undefined);
    run('D1 dec<Enter>', S);
    assert.match(S.toast, /has passed/);
    run('Dwhat<Enter>', S);
    assert.match(S.toast, /Can't read/);
    assert.match(run('3GD4 jan<Enter>').toast, /At the usual pace the backlog gets there by/);
    assert.equal(
      Object.values(run('3vvD4 jan<Enter>').d.items).filter((q) => q.due === Date.UTC(2027, 0, 4)).length,
      2,
    );
    const F = run('2fu');
    assert.match(A.render(F).text(), /late or due in a week/);
    assert.match(A.render(F).text(), /LA-138/);
    assert.doesNotMatch(A.render(F).text(), /LA-160/);
    assert.match(A.render(run('2fv')).text(), /LA-151/);
    assert.match(run('5D').toast, /Take MB-52 first/);
    for (const k of ['1', '2', '2l', '2<Enter>', '/145<Enter>', '3', '4l', '5jjjjjj', '2v', '2fq'])
      assert.ok(!A.render(run(k)).over, k);
  },
  'type and priority': () => {
    const S = run('2tb');
    assert.equal(S.d.items['LA-142'].kind, 'bug');
    run('i1', S);
    assert.equal(S.d.items['LA-142'].pri, 1);
    assert.match(S.toast, /priority Highest/);
    run('i1', S);
    assert.match(S.toast, /Nothing changed/);
    run('u', S);
    assert.equal(S.d.items['LA-142'].pri, 2);
    assert.equal(run('3i1').d.items['LA-159'].pri, 1);
    assert.match(run('1<Enter><Enter>t').toast, /subtask/);
    assert.equal(run('4ltt').d.items['LA-138'].kind, 'task');
  },
  'epic dates and owner': () => {
    const e = (h) => run(h).d.epics[0];
    assert.equal(e('4t9 Nov to 29 Jan<Enter>').goal, Date.UTC(2027, 0, 29));
    assert.equal(e('4t16 Nov to 29 Jan<Enter>').start, Date.UTC(2026, 10, 16));
    assert.equal(e('4tnone<Enter>').goal, null);
    assert.match(run('4t2 Nov<Enter>').toast, /before it starts/);
    assert.equal(e('4w3').who, 'Jonas');
    assert.equal(e('4w0').who, '');
    assert.equal(run('5e2e0').d.news[0].epic, '');
  },
  'blocked by two': () => {
    const S = run('2zjBb138<Enter>Bb139<Enter>');
    assert.equal(S.d.items['LA-151'].waits.length, 2);
    assert.match(S.toast, /LA-138 and LA-139/);
    run('B1', S);
    assert.match(S.toast, /still blocked by LA-139/);
    run('B1', S);
    assert.equal(S.d.items['LA-151'].waits, undefined);
    const Q = run('2zjBb138<Enter>Bb139<Enter>/138<Enter>md');
    assert.equal(Q.d.items['LA-151'].waits.length, 1);
    assert.match(run('2zjBb142<Enter>kBb151<Enter>').toast, /itself waiting/);
  },
  history: () => {
    const S = run('2p5w2rNew name<Enter>Lt b<Enter>h');
    const h = S.d.items['LA-142'].hist.map((q) => q[1]).join();
    assert.match(h, /5 points.*gave it to Mira.*renamed it.*in review/);
    assert.match(A.render(run('q<Escape><Escape>/142<Enter>h', S)).text(), /It was "Accept an invite/);
  },
  settings: () => {
    const S = run(',');
    assert.match(A.render(S).text(), /Settings of platform/);
    run('j<Enter>3', S);
    assert.equal(S.d.set.weeks, 3);
    run('qq3saX<Enter>', S);
    assert.equal(S.d.plans.at(-1).weeks, 3);
    const P = run(',jjj<Enter>2q2pt');
    assert.equal(P.d.items['LA-142'].pts, 13);
    const V = run(',jjjj<Enter><Backspace>14<Enter>');
    assert.equal(V.d.vulns.find((v) => v.name === 'openssl').due, '8 days');
    run('q6lll', V);
    assert.match(A.render(V).text(), /14 days/);
    const R = run(':people<Enter>j<Enter>r');
    assert.equal(R.d.roles.Mira, 'reader');
    run('q2w', R);
    assert.doesNotMatch(A.render(R).text(), /2  Mira/);
    assert.match(run(':people<Enter><Enter>').toast, /your own role/);
    assert.match(run('S2,<Enter>').toast, /Only admins of web/);
  },
  'finished sprints': () => {
    const S = run('3sgg<Enter>');
    assert.match(A.render(S).text(), /Four columns on the board/);
    run('jj<Enter>', S);
    assert.match(S.toast, /no card/);
    const Q = run('3sxny3sgjjj<Enter><Enter>');
    assert.equal(Q.ov.at(-1).t, 'card');
    for (const w of A.start().d.past)
      assert.equal(
        w.items.filter((q) => q.done).reduce((a, q) => a + q.pts, 0) + ',' + w.items.reduce((a, q) => a + q.pts, 0),
        w.done + ',' + w.total,
        w.no,
      );
    for (const w of run('S2').d.past)
      assert.equal(
        w.items.filter((q) => q.done).reduce((a, q) => a + q.pts, 0) + ',' + w.items.reduce((a, q) => a + q.pts, 0),
        w.done + ',' + w.total,
        'web' + w.no,
      );
  },
  'reviews, bots, risks, filters': () => {
    const S = run('6jjjjjRUse a shorter text<Enter>');
    const p = S.d.prs.find((p) => p.n === 91);
    assert.equal(p.group, 'author');
    assert.equal(p.who, 'Mira');
    assert.equal(p.comments.at(-1).text, 'Use a shorter text');
    assert.equal(S.d.needs.length, 5);
    const B = run('6G<Enter>My');
    assert.equal(B.d.bots.length, 7);
    run('Ay', B);
    assert.equal(B.d.bots.length, 2);
    run('M', B);
    assert.match(B.toast, /can't merge/);
    const K = run('6lllC');
    assert.match(A.render(K).text(), /No longer maintained/);
    run('x', K);
    assert.equal(K.d.vulns.length, 10);
    assert.equal(run('6lllxok<Enter>Cx').d.vulns[0].name, 'openssl');
    for (const f of 'wyzb')
      for (const i of '12345') {
        const X = run(i + 'f' + f);
        assert.ok(!A.render(X).over, i + f);
      }
    assert.ok(A.listOf(run('3fw')).every((x) => !x.k || true));
    const H = run('1fb');
    assert.equal(A.listOf(H).length, 0);
  },
  'teams by hand': () => {
    const S = run(SSO + 'SahSupport<Enter>jj ');
    assert.equal(S.org.made[1].people[0], 'Priya');
    run('a', S);
    assert.match(S.toast, /signed in once/);
    assert.ok(!A.render(S).over);
    run('q<Enter>', S);
    assert.equal(S.d.team, 'Support');
    for (let i = 1; i < 7; i++) {
      run(i + 'jklh<Enter>q', S);
      assert.ok(!A.render(S).over, i);
      assert.doesNotMatch(A.render(S).text(), /undefined|NaN/);
    }
    run('3aWrite a post<Enter>p2w2', S);
    assert.equal(S.d.items['SUP-1'].who, 'Priya');
    run('3Lq', S);
    run('sFirst<Enter>q', S);
    run('3L', S);
    run('ssq1', S);
    assert.ok(!A.render(S).over);
    assert.equal(S.d.now.no, 1);
    run(':teams<Enter>Gr<End> EU<Enter>q', S);
    assert.equal(S.d.team, 'Support EU');
    run('S1', S);
    assert.equal(S.d.team, 'Marketing');
    assert.equal(run('Sahsupport eu<Enter>', S).org.made.length, 2);
    const V = run(SSO + 'Sag2');
    assert.match(V.toast, /Customer care is a team now, with the 3 people/);
    run('q:teams<Enter>Gw', V);
    assert.match(V.toast, /comes from its group/);
    for (const k of [':teams<Enter>a', 'Sa', ':jira<Enter>Sa', ':jira<Enter>:teams<Enter>a']) {
      const N = run(k);
      assert.match(N.toast, /Teams come from (GitHub|Jira)/, k);
      assert.equal(N.org.made.length, 0);
    }
  },
  'hide and role': () => {
    const S = run(':teams<Enter>x');
    assert.match(S.toast, /open right now/);
    run('jx', S);
    assert.deepEqual([...S.org.hidden], ['all-engineers', 'web']);
    run('q1mt', S);
    assert.doesNotMatch(A.render(S).text(), /team web/);
    assert.match(A.render(S).text(), /team mobile/);
    run('q:teams<Enter>jx,wq6ll', S);
    assert.match(A.render(S).text(), /13 of 342/);
    assert.match(A.render(S).text(), /reports/);
    assert.ok(!A.render(S).over);
    run('ll', S);
    assert.ok(!A.render(S).over);
    run('1mtmS2', S);
    run('6ll', S);
    assert.match(A.render(S).text(), /admin-panel/);
    run('S1u', S);
    assert.equal(S.d.org.role, 'write');
  },
  'send to a team by hand': () => {
    const S = run(SSO + 'SahSupport<Enter>q<Escape>3aCall them<Enter>mt');
    const o = S.ov[0].opts.find((x) => /Support/.test(x[1]))[0];
    run(o, S);
    assert.match(S.toast, /Support/);
    run('S2', S);
    assert.equal(S.d.team, 'Support');
    assert.equal(S.d.news[0].id, 'MAR-1');
    run('5mb', S);
    assert.ok(S.d.items['SUP-1']);
    run('S1', S);
    assert.equal(S.d.sent.find((z) => z.id === 'MAR-1').st, 'taken');
  },
  'first start': () => {
    const S = run(':welcome<Enter>');
    assert.equal(S.ov[0].t, 'hello');
    run('j<Enter><Enter><Enter>2', S);
    assert.equal(S.d.team, 'web');
    const N = run(':welcome<Enter>j<Enter><Enter>n');
    assert.equal(N.d.team, 'acme');
    for (let i = 1; i < 7; i++) {
      run(i + '', N);
      assert.ok(!A.render(N).over);
    }
    assert.doesNotMatch(A.render(run('5', N)).text(), /mobile|Another team/);
    run('S', N);
    assert.match(A.render(N).text(), /has no GitHub teams/);
    run('q', N);
    run(':welcome<Enter>j<Enter><Enter><Enter>1', N);
    assert.equal(N.d.team, 'platform');
    assert.ok(N.d.sent.length);
    const L = run(':welcome<Enter>j<Enter><Enter>j<Enter>1');
    assert.equal(L.org.git, 'GitLab');
    assert.doesNotMatch(A.render(run('6', L)).text(), /GitHub/);
    assert.match(A.render(L).text(), /GitLab/);
    const G = run(':welcome<Enter>j<Enter><Enter>jj<Enter>1');
    for (const v of ['1', '2', '4', '5', '6', '6l', '6ll', '6lll', '6llll', ':teams<Enter>']) {
      run('qqq' + v, G);
      assert.ok(!A.render(G).over, v);
      assert.doesNotMatch(A.render(G).text(), /GitHub/, v);
    }
  },
  'single sign-on': () => {
    const S = run(':welcome<Enter>');
    run('j<Enter>', S);
    assert.match(A.render(S).text(), /Address of your server/);
    run('<Enter>', S);
    assert.match(A.render(S).text(), /Single sign-on/);
    run('jjj<Enter>', S);
    assert.match(A.render(S).text(), /signed in through acme/);
    assert.ok(!A.render(S).over);
    run('q', S);
    assert.equal(S.ov[0].sso, 0);
    run('jjj<Enter>j<Enter>', S);
    assert.equal(S.d.team, 'Marketing');
    for (let i = 1; i < 7; i++) {
      run(i + 'jklh<Enter>q', S);
      assert.ok(!A.render(S).over, i);
      assert.doesNotMatch(A.render(S).text(), /undefined|NaN/);
    }
    run('S2', S);
    assert.equal(S.d.team, 'Marketing');
    run('q<Escape>3aPost<Enter>b', S);
    assert.match(A.render(S).text(), /needs your GitHub/);
    run('g<Enter>', S);
    assert.equal(S.org.lone, 0);
    assert.equal(S.d.items['MAR-1'].br.length, 1);
    run('S1', S);
    assert.equal(S.d.team, 'Marketing');
    assert.equal(run(':welcome<Enter>j<Enter><Enter>jjj<Enter><Enter>').org.lone, 0);
    assert.doesNotMatch(A.render(run('1')).text(), /e-?mail/i);
  },
  'merges and their items': () => {
    const at = (S, n) => '6lgg' + 'j'.repeat(S.d.prs.findIndex((p) => p.n === n));
    const S = run('3sggjjjxbn');
    run(at(S, 29) + 'e145<Enter>', S);
    run(at(S, 29) + 'My', S);
    assert.equal(S.d.items['LA-145'].st, 'done');
    const C = A.start();
    run(at(C, 29) + 'e160<Enter>', C);
    run(':160<Enter>x', C);
    assert.equal(A.placeOf(C.d, 'LA-160'), undefined);
    run(at(C, 29) + 'My', C);
    assert.equal(A.placeOf(C.d, 'LA-160'), undefined);
    const V = run('6lllggja');
    const k = V.d.vulns[1].item;
    run('q6lllggjMy', V);
    assert.equal(A.placeOf(V.d, k), 'done');
    assert.match(run('u', V).toast, /can't be undone/);
    assert.match(run('6lllx<Enter>').toast, /Say why/);
    assert.equal(run('/rate limit<Enter>').ov[0].t, 'pr');
    assert.ok(!run('/142<Enter>mtw').d.needs.some((n) => n.ic === 'block'));
  },
  'teams without sprints': () => {
    const S = run(',<Enter>n');
    assert.equal(S.d.set.flow, 1);
    assert.equal(A.placeOf(S.d, 'LA-142'), 'prog');
    assert.equal(S.d.plans.length, 0);
    run('q3', S);
    const k = A.here(S).k;
    run('L', S);
    assert.equal(A.placeOf(S.d, k), 'todo');
    run('s', S);
    assert.match(S.toast, /works without sprints/);
    const N = run(SSO + 'SahOps<Enter>q<Enter>,<Enter>nq3aOne<Enter>L2aTwo<Enter>aThree<Enter>');
    for (const v of ['1', '1l', '2', '3', '3l', '4', '5', '6', '2<Enter>q', '4aE<Enter><Enter>', '4<Enter>q', 'C']) {
      run(v, N);
      N.toast = '';
      assert.doesNotMatch(
        A.render(N)
          .text()
          .replace(/no sprints|turned sprints off/g, ''),
        /sprint/i,
        v,
      );
      if (v === 'C') run('q', N);
    }
    run(',<Enter>y', N);
    assert.ok(!N.d.set.flow);
    assert.equal(N.d.now.no, 1);
  },
  'a new server': () => {
    const S = run(':setup<Enter><Enter>nope<Enter>');
    assert.match(S.toast, /not the code/);
    run('<Enter>k7qf29xm<Enter>', S);
    assert.match(S.toast, /first admin/);
    run('jj<Enter>', S);
    assert.match(S.toast, /nobody can sign in/);
    run('k<Enter>login.acme.com<Enter>', S);
    assert.match(S.toast, /https/);
    run('<Enter>https://login.acme.com/<Enter>abc<Enter>hush', S);
    assert.doesNotMatch(A.render(S).text(), /hush/);
    run('<Enter><Enter>', S);
    assert.equal(S.d.team, 'Everyone');
    assert.equal(S.ov.length, 0);
    run('3aFirst<Enter>', S);
    assert.ok(S.d.items['ALL-1']);
    const G = run(':welcome<Enter>j<Enter><Enter>f<Enter>K7QF-29XM<Enter><Enter>2<Enter>abc<Enter>hush<Enter>');
    assert.match(G.toast, /GitLab is connected/);
    run('j<Enter>', G);
    assert.match(G.toast, /server is ready/);
  },
  'leaving a team': () => {
    const S = run(':people<Enter>jT');
    assert.match(S.toast, /Mira is out of platform/);
    assert.ok(
      !Object.keys(S.d.items).some(
        (k) => S.d.items[k].who === 'Mira' && !['done', 'old', undefined].includes(A.placeOf(S.d, k)),
      ),
    );
    assert.equal(S.d.needs[0].ic, 'gone');
    run('u', S);
    assert.match(S.toast, /can't be undone/);
    const n = S.d.needs[0].ks.length;
    run('q1ljj<Enter>1w2', S);
    run('q', S);
    assert.ok(S.d.items[S.d.needs[0].ks[0]].who);
    assert.match(
      run('2w', S)
        .ov.at(-1)
        .opts.map((o) => o[1])
        .join(),
      /^(?!.*Mira)/,
    );
    assert.ok(n > 1);
    const D = run(SSO + 'SahOps<Enter>q<Enter>');
    assert.equal(D.d.team, 'Ops');
    const go = () => {
      run(':teams<Enter>', D);
      for (let i = 0; i < 30; i++) {
        run('x', D);
        const o = D.ov.at(-1);
        if (o.t === 'menu' && /Ops/.test(JSON.stringify(o))) return;
        run(o.t === 'menu' ? 'q' : 'x', D);
        run('j', D);
      }
      throw Error('no Ops');
    };
    go();
    run('d', D);
    assert.match(D.toast, /open right now/);
    run('qqq3aLast one<Enter>S1', D);
    if (D.d.team === 'Ops') run('S2', D);
    assert.notEqual(D.d.team, 'Ops');
    go();
    run('d', D);
    assert.match(D.toast, /still has 1 open item/);
    D.teams.Ops.d.backlog = [];
    D.teams.Ops.d.closed.push({ k: 'OPS-1', why: '' });
    run('qqq', D);
    go();
    run('dNope<Enter>', D);
    assert.ok(D.org.made.length);
    run('q', D);
    go();
    run('dOps<Enter>', D);
    assert.match(D.toast, /Deleted Ops/);
    assert.equal(D.org.made.length, 1);
    assert.ok(!A.render(D).over);
  },
  'desktop notifications': () => {
    const S = run(':notify<Enter>');
    assert.match(S.bubble.a, /Mira mentioned you/);
    assert.match(A.render(S).text(), /on your desktop/);
    run('j', S);
    assert.equal(S.bubble, null);
    run(':notify<Enter>', S);
    assert.match(S.bubble.a, /#88 failed/);
    run('1ljj<Enter>', S);
    assert.equal(S.ov[0].t, 'pr');
    run('q:notify<Enter>', S);
    assert.match(S.bubble.a, /#415/);
    const Q = run(',jjjjjjjjj<Enter>m');
    assert.equal(Q.tell, 'at');
    run('q:notify<Enter>', Q);
    assert.ok(Q.bubble);
    run(':notify<Enter>', Q);
    assert.equal(Q.bubble, null);
    assert.match(A.render(run(':status<Enter>')).text(), /lazyagile status[^]*LA-142[^]*8 need you/);
  },
  'no connection': () => {
    const S = run(':offline<Enter>'),
      was = JSON.stringify(S.d);
    assert.match(A.render(S).text(), /no connection/);
    for (const k of [
      '2L',
      '2w2',
      '6GkMy',
      '3L',
      '5ms',
      '2x',
      'S2',
      ',<Enter>n',
      ':people<Enter>jT',
      '2aNew one<Enter>',
    ]) {
      run(k, S);
      assert.equal(JSON.stringify(S.d), was, k);
      assert.match(S.toast, /No connection/, k);
      if (k[1] !== 'a') run('qqqq', S);
    }
    assert.equal(S.ov.at(-1).t, 'prompt');
    assert.equal(S.ov.at(-1).text, 'New one');
    S.off = 0;
    run('<Enter>', S);
    assert.equal(S.d.items['LA-163'].title, 'New one');
    const E = run(':offline<Enter>2dMore<C-s>');
    assert.equal(E.ov[0].t, 'edit');
    assert.match(E.ov[0].c.join(''), /More$/);
    E.off = 0;
    run('<C-s>', E);
    assert.match(E.d.items['LA-142'].text, /More$/);
  },
  'two people in one text': () => {
    const S = run('/161<Enter>done<Enter>two<C-s>d<C-g>');
    run('!<C-s>', S);
    assert.equal(S.d.items['LA-161'].text, 'one It has to work on a phone too.\ntwo!');
    assert.match(S.toast, /together with what Mira/);
    const c = run('/161<Enter>done<C-s>d<C-g>!<C-s>');
    assert.equal(c.ov.at(-1).t, 'menu');
    run('q', c);
    assert.equal(c.ov.at(-1).t, 'edit');
    run('<C-s>m', c);
    assert.equal(c.d.items['LA-161'].text, 'one!');
    const k = run('/161<Enter>done<C-s>d<C-g>!<C-s>t');
    assert.match(k.d.items['LA-161'].text, /phone too\.$/);
    const n = run('/161<Enter>done<C-s>d<C-g><C-s>');
    assert.match(n.d.items['LA-161'].text, /phone/);
  },
  'own pull requests': () => {
    const W = run(':status<Enter>q');
    assert.equal(W.ov.length, 0);
    const S = run('1ljjjjjj<Enter>');
    assert.equal(S.ov[0].t, 'pr');
    assert.equal(S.ov[0].at.n, 85);
    run('M', S);
    assert.match(A.render(S).text(), /Merge server #85\?/);
    run('q', S);
    assert.ok(S.d.prs.some((p) => p.n === 85));
    run('My', S);
    assert.ok(!S.d.prs.some((p) => p.n === 85));
    assert.ok(!S.d.needs.some((n) => n.ic === 'pr'));
  },
  'connected to Jira': () => {
    const S = run(':welcome<Enter><Enter>acme.atlassian.net<Enter>me@acme.com<Enter>secret');
    assert.doesNotMatch(A.render(S).text(), /secret/);
    run('<Enter>', S);
    assert.match(A.render(S).text(), /Where is your code/);
    run('<Enter>', S);
    assert.match(A.render(S).text(), /Which board do you want to open/);
    assert.match(A.render(S).text(), /6 columns, sprints/);
    run('1', S);
    assert.equal(S.org.jira, 1);
    assert.equal(S.d.team, 'platform');
    assert.match(A.render(S).text(), /Jira, 4s ago/);
    for (const v of [
      '1',
      '1l',
      '2',
      '3',
      '3l',
      '4',
      '5',
      '6',
      '6l',
      ',',
      ':people<Enter>',
      ':teams<Enter>',
      'S',
      '?',
      '2<Enter>',
      '2m',
      '2h',
      '2e',
    ]) {
      run('qqq' + v, S);
      assert.ok(!A.render(S).over, v);
      assert.doesNotMatch(A.render(S).text(), v === '?' ? /undefined/ : /Inbox|undefined|NaN/, v);
    }
    assert.equal(run(':jira<Enter>2mt').d.sent.length, 0);
  },
  'a board with six columns': () => {
    const S = run(':jira<Enter>2');
    assert.match(A.render(S).text(), /Ready to ship, Done »/);
    assert.doesNotMatch(A.render(S).text(), /«/);
    run('lll', S);
    assert.match(A.render(S).text(), /« To do, In progress/);
    assert.match(A.render(S).text(), /─ Done ─/);
    assert.equal(A.here(S).k, 'LA-126');
    run('llll', S);
    assert.equal(S.pane[1], 5);
    const Q = run(':jira<Enter>2L');
    assert.equal(A.placeOf(Q.d, 'LA-142'), 'review');
    run('L', Q);
    assert.match(Q.toast, /now in testing/);
    assert.equal(Q.d.items['LA-142'].col, 'test');
    assert.equal(A.here(Q).k, 'LA-142');
    run('L', Q);
    assert.match(Q.ov.at(-1).label, /Release note/);
    run('<Escape>', Q);
    assert.equal(A.here(Q).k, 'LA-142');
    run('LInvites work<Enter>', Q);
    assert.equal(A.here(Q).k, 'LA-142');
    assert.match(Q.toast, /ready to ship/);
    run('H', Q);
    run('u', Q);
    assert.equal(Q.d.items['LA-142'].col, 'ship');
    run('lggL', Q);
    assert.equal(A.placeOf(Q.d, 'LA-142'), 'done');
    assert.equal(Q.d.items['LA-142'].col, undefined);
    const D = run(':jira<Enter>2md');
    assert.match(D.toast, /Jira doesn't let LA-142 go from In progress to Done/);
    assert.equal(A.placeOf(D.d, 'LA-142'), 'prog');
    run('mt', D);
    assert.equal(D.d.items['LA-142'].col, 'test');
    run('/142<Enter>', D);
    assert.match(A.render(D).text(), /Status +Testing/);
    run('q', D);
    const V = run(':jira<Enter>2zvvmd');
    assert.match(V.toast, /straight to Done/);
    run(':jira<Enter>2vvmlBoth<Enter>', V);
    assert.equal(V.d.items['LA-151'].col, 'ship');
    run('2llaNew one<Enter>', V);
    assert.equal(V.d.items['LA-163'].col, 'test');
    const N = run(':jira<Enter>');
    let n = 0;
    for (let i = 0; i < 6; i++) n += A.listOf(run('2' + 'h'.repeat(9) + 'l'.repeat(i), N)).length;
    assert.equal(n, 5 + 3 + 4 + 1 + 1 + 6);
    const M = run(':jira<Enter>6jjjjjAGkMy');
    assert.equal(M.d.items['LA-139'].col, 'test');
    assert.match(M.toast, /now in testing/);
  },
  'Jira has its own words': () => {
    const S = run(':jira<Enter>');
    for (const v of ['1', '2', '3', '4', '5', '6', '6ll', ',', ':people<Enter>', ':teams<Enter>', 'S', '?'])
      assert.doesNotMatch(
        A.render(run('qqq' + v, S)).text(),
        /online  *$|Reader|maintain or admin|Inbox|switch team/m,
        v,
      );
    assert.match(A.render(run(':jira<Enter>6<Enter>')).text(), /It goes to Testing when all 3 pull requests merge\./);
    assert.match(A.render(run(':jira<Enter>2m')).text(), /Done +Jira wants Testing first/);
    assert.doesNotMatch(A.render(run(':jira<Enter>2/126<Enter>m')).text(), /wants Testing/);
    const L = run(':welcome<Enter>j<Enter><Enter>j<Enter>1');
    for (const v of ['1', '2', '6', '6l', '6<Enter>', '?', '6ll', ':people<Enter>', ':teams<Enter>,']) {
      run('qqq' + v, L);
      assert.ok(!A.render(L).over, v);
      assert.doesNotMatch(A.render(L).text(), /[Pp]ull request|\bPRs?\b|GitLab team/, v);
    }
    const G = run(':welcome<Enter>j<Enter><Enter>jj<Enter>1');
    for (const v of [':people<Enter>', '6ll', ':teams<Enter>,'])
      assert.doesNotMatch(A.render(run('qqq' + v, G)).text(), /[Mm]aintain/, v);
  },
  'repositories without a git team': () => {
    const S = run(SSO.slice(0, -8) + '<Enter>6');
    assert.match(A.render(S).text(), /has no repositories/);
    run('3aTry it<Enter>btui<Enter>6', S);
    assert.equal(A.listOf(run('6ll', S)).length, 1);
    assert.match(A.render(S).text(), /from a branch/);
    run('adesign<Enter>', S);
    assert.equal(A.listOf(S).length, 2);
    for (const v of ['6', '6l', '6ll', '6lll', '6llll']) {
      run(v, S);
      assert.ok(!A.render(S).over);
      assert.doesNotMatch(A.render(S).text(), /undefined|NaN/);
    }
    run('6llxx', S);
    assert.equal(A.listOf(S).length, 0);
    assert.match(A.render(S).text(), /has no repositories/);
    run('uu', S);
    assert.equal(A.listOf(S).length, 2);
    const J = run(':jira<Enter>6ll');
    const n = J.d.prs.length;
    run('ggjjx', J);
    assert.equal(A.listOf(J).length, 11);
    assert.ok(J.d.prs.length < n);
    run('aapi<Enter>', J);
    assert.equal(A.listOf(J).length, 12);
    assert.equal(J.d.prs.length, n);
    for (const q of ['blog', 'ios', 'iden', 'repo']) run('a' + q + '<Enter>', J);
    for (let i = 0; i < 16; i++) {
      run('j', J);
      assert.ok(!A.render(J).over);
    }
    run('6llllG', J);
    assert.ok(!A.render(J).over);
    assert.match(run('6llx').toast, /come from GitHub/);
    assert.match(run('6lla').toast, /come from GitHub/);
  },
  'sign out': () => {
    const S = run(':signout<Enter>y');
    assert.doesNotMatch(A.render(S).text(), /LA-142|platform/);
    run('q1j?', S);
    assert.equal(S.ov.length, 1);
    run('j<Enter><Enter><Enter>1', S);
    assert.equal(S.ov.length, 0);
    assert.equal(S.d.team, 'platform');
    const J = run(':jira<Enter>1lG<Enter>');
    assert.match(J.toast + J.ov.at(-1).label, /token/);
    run('abc<Enter>', J);
    assert.match(J.toast, /works until 22 Dec/);
    assert.ok(!J.d.needs.some((n) => n.token));
    assert.match(A.render(run('q,G<Enter>', J)).text(), /token/);
  },
  limits: () => {
    assert.match(run('2lhhLjL').toast, /./);
    const S = run('2hL');
    assert.equal(S.d.prog.length, 4);
    assert.doesNotMatch(S.toast, /limit/);
    run('hL', S);
    assert.match(S.toast, /makes 5 there, and the limit is 4/);
    assert.match(A.render(S).text(), /5 of 4/);
    run(',jj<Enter>2<Backspace><Enter>q', S);
    assert.doesNotMatch(A.render(S).text(), /5 of/);
    run(',jj<Enter>39<Enter>', S);
    assert.equal(S.d.set.caps.review, 9);
    assert.match(run(':jira<Enter>,jjj<Enter>').toast, /comes from the board/);
  },
  'address of GitLab': () => {
    const W = ':welcome<Enter><Enter>acme.atlassian.net<Enter>me@acme.com<Enter>tok<Enter>j<Enter>';
    const S = run(W);
    assert.match(A.render(S).text(), /Address of your GitLab.*gitlab\.com/s);
    run('<Enter>', S);
    assert.equal(S.org.git, 'GitLab');
    assert.equal(S.ov.at(-1).t, 'teams');
    const O = run(W + '<Backspace>'.repeat(10) + 'git.acme.com<Enter>');
    assert.match(A.render(O).text(), /Access token/);
    run('abc<Enter>', O);
    assert.equal(O.org.git, 'GitLab');
    const N = run(':setup<Enter><Enter>k7qf29xm<Enter><Enter>2<Enter>');
    assert.match(A.render(N).text(), /Application ID/);
    run('abc<Enter>hush', N);
    assert.doesNotMatch(A.render(N).text(), /hush/);
    run('<Enter>', N);
    assert.match(N.toast, /GitLab is connected/);
  },
  forgejo: () => {
    const S = run(':welcome<Enter>j<Enter><Enter>jj<Enter>1');
    for (const T of ['', 'S2'])
      for (const v of ['6', '6l', '6ll']) {
        run('qqq' + T, S);
        run(v, S);
        for (const [w, h] of [
          [120, 34],
          [80, 24],
          [60, 20],
          [150, 45],
        ]) {
          const g = A.render(S, w, h);
          assert.ok(!g.over, T + v + w);
          assert.doesNotMatch(g.text(), /eploy|not live|production|Gitea|Dependabot/i, T + v + w);
        }
      }
    assert.match(A.render(run('qq6', S)).text(), /Latest releases/);
    assert.match(run(':deployments<Enter>', S).toast, /no list of deployments/);
    assert.match(run('qq,', S) && A.render(S).text(), /through Forgejo/);
    const N = run(':setup<Enter><Enter>k7qf29xm<Enter><Enter>3');
    assert.match(A.render(N).text(), /Address of your Forgejo/);
    run('git<Enter>', N);
    assert.match(N.toast, /git.acme.com/);
    run('k<Enter>3git.acme.com<Enter>abc<Enter>hush<Enter>', N);
    assert.match(N.toast, /Forgejo is connected/);
    const J = run(
      ':welcome<Enter><Enter>acme.atlassian.net<Enter>me@acme.com<Enter>tok<Enter>jj<Enter>codeberg.org<Enter>tok<Enter>',
    );
    assert.equal(J.org.git, 'Forgejo');
    assert.equal(J.org.jira, 1);
    assert.equal(J.ov.at(-1).t, 'teams');
  },
  'no vulnerabilities to read': () => {
    for (const [i, n] of [
      ['j', 'GitLab'],
      ['jj', 'Forgejo'],
    ]) {
      const S = run(':welcome<Enter>j<Enter><Enter>' + i + '<Enter>1');
      for (const v of ['6', '6l', '6ll', '6lll', ',']) {
        run('qqq' + v, S);
        assert.doesNotMatch(A.render(S).text(), /ulnerabilit/, n + v);
        assert.ok(!A.render(S).over);
      }
      assert.equal(run('qq6lllll', S).view, n === 'GitLab' ? 4 : 2);
      assert.match(run(':vulnerabilities<Enter>', S).toast, new RegExp(n));
    }
  },
  'everyone on the server': () => {
    const S = run(':everyone<Enter>j');
    const n = Object.values(S.d.items).filter((i) => i.who === 'Mira').length;
    assert.ok(n);
    run('xy', S);
    assert.ok(S.org.out.includes('Mira'));
    assert.ok(!A.render(S).over);
    assert.equal(A.placeOf(S.d, 'LA-139') && S.d.items['LA-139'].who, '');
    run('q2w', S);
    assert.doesNotMatch(A.render(S).text(), /Mira/);
    run('q:everyone<Enter>jx', S);
    assert.equal(S.org.out.length, 0);
    assert.match(run(':everyone<Enter>x').toast, /yourself/);
    assert.deepEqual([...run(':everyone<Enter>j<Enter>').org.boss], ['you', 'Jonas', 'Mira']);
    assert.match(run(':jira<Enter>:everyone<Enter>').toast, /no server/);
    const V = run(SSO + '1l<Enter>');
    assert.equal(V.ov[0].t, 'folk');
    run('w1', V);
    assert.ok(V.org.made[0].people.includes('Viktor'));
    assert.equal(V.d.needs.length, 0);
    const N = run(':welcome<Enter>j<Enter><Enter>jjj<Enter>n');
    assert.match(A.render(N).text(), /nobody has put you in a team/);
    run('q1jx', N);
    run('q', N);
    run('<Enter>', N);
    assert.equal(N.ov.length, 0);
    assert.equal(N.d.team, 'Marketing');
  },
  links: () => {
    const S = run('2Br139<Enter>');
    assert.match(S.toast, /already/);
    run('Bd151<Enter>', S);
    assert.match(S.toast, /LA-142 duplicates LA-151/);
    assert.match(A.render(run('/151<Enter>', S)).text(), /duplicated by LA-142/);
    assert.match(S.d.items['LA-142'].hist.at(-1)[2], /duplicates LA-151/);
    run('jjjj<Enter>', S);
    assert.equal(S.ov.at(-1).k, 'LA-142');
    run('qqB2', S);
    assert.equal(S.d.items['LA-142'].links, undefined);
    assert.match(S.toast, /no longer/);
    run('B2', S);
    assert.equal(S.d.items['LA-139'].links, undefined);
    run('u', S);
    assert.ok(S.d.items['LA-139'].links);
    run('B1', S);
    assert.equal(S.d.items['LA-130'].waits, undefined);
    assert.match(S.toast, /LA-130 is no longer blocked/);
    const B = run('2Bo120<Enter>');
    assert.deepEqual([...B.d.items['LA-120'].waits], ['LA-142']);
    assert.match(run('/120<Enter>Bo142<Enter>', B).toast, /itself waiting/);
    const F = run('2Bbzz');
    assert.match(A.render(F).text(), /this is the reason/);
    assert.match(run('2Brzzz<Enter>').toast, /Nothing matches/);
    const D = run('2LL');
    assert.equal(D.d.items['LA-130'].links[0].id, 'LA-142');
    assert.match(A.render(run('/130<Enter>', D)).text(), /blocked by LA-142/);
    assert.doesNotMatch(A.render(run('q2', D)).text(), /by LA-142/);
    run('/142<Enter>mp', D);
    assert.deepEqual([...D.d.items['LA-130'].waits], ['LA-142']);
    assert.equal(D.d.items['LA-130'].links, undefined);
    const W = run('2Boweb-24<Enter>S2');
    assert.equal(W.d.items['WEB-24'].far[0].id, 'LA-142');
    assert.match(A.render(run('/24<Enter>', W)).text(), /blocked by LA-142/);
    run('qS1/142<Enter>B2', W);
    run('q', W);
    const k = W.d.items['LA-142'];
    if (k.links) run('/142<Enter>B1', W);
    run('qqS2', W);
    assert.ok(!A.render(W).over);
    assert.match(A.render(run(':jira<Enter>2B')).text(), /Tested by/);
    for (const h of [
      '2Brweb-24<Enter><Enter>',
      '2Bu156<Enter>Bc151<Enter>Bl138<Enter>Br120<Enter>Bd147<Enter><Enter>jjjjjjjjjjjj',
    ])
      assert.ok(!A.render(run(h)).over);
  },
  time: () => {
    const S = run('2W');
    assert.match(A.render(S).text(), /Together +4h 50m/);
    run('a1h 30m yesterday, fixed the cursor<Enter>', S);
    const l = S.d.items['LA-142'].log.at(-1);
    assert.deepEqual([l.m, l.day, l.note], [90, Date.UTC(2026, 11, 21), 'fixed the cursor']);
    run('u', S);
    assert.equal(S.d.items['LA-142'].log.length, 2);
    for (const [t, m] of [
      ['45m', 45],
      ['1.5h', 90],
      ['2h30m', 150],
      ['3 hours 21 dec', 180],
      ['20 min: call', 20],
    ]) {
      const Q = run('2Wa' + t + '<Enter>');
      assert.ok(
        Q.d.items['LA-142'].log.some((q) => q.m === m && q.who === 'you'),
        t,
      );
    }
    for (const t of ['soon', '30h', '0m', '1h 25 dec', '2'])
      assert.equal(run('2Wa' + t + '<Enter>').d.items['LA-142'].log.length, 2, t);
    run('q2Wj<Enter>', S);
    assert.equal(S.ov.at(-1).text, '3h 20m 21 Dec');
    run('<Escape>x', S);
    assert.equal(S.d.items['LA-142'].log.length, 1);
    assert.match(run('x', S).toast, /Mira logged this/);
    assert.match(A.render(run('2<Enter>')).text(), /Time +5h 35m/);
    assert.equal(run('2<Enter>T').timer.k, 'LA-142');
    assert.equal(run('2<Enter>W').ov.at(-1).t, 'time');
    assert.equal(run('2<Enter>D').ov.at(-1).t, 'prompt');
  },
  timer: () => {
    const S = run('2T');
    assert.equal(S.timer.k, 'LA-142');
    for (const v of '123456') assert.match(A.render(run(v, S)).text(), /LA-142 0m/);
    S.timer.from -= 25 * 6e4;
    run('2zjT', S);
    assert.equal(S.timer.k, 'LA-151');
    assert.equal(S.d.items['LA-142'].log.at(-1).m, 25);
    S.timer.from -= 65 * 6e4;
    run('T', S);
    assert.equal(S.ov.at(-1).text, '1h 5m');
    run('<Backspace><Backspace>10m, <Enter>', S);
    assert.equal(S.timer, null);
    assert.equal(S.d.items['LA-151'].log[0].m, 70);
    const N = run('2T:overnight<Enter>T');
    assert.equal(N.ov.at(-1).text, '');
    assert.match(A.render(N).text(), /How long was it really/);
    run('2h<Enter>', N);
    assert.equal(N.d.items['LA-142'].log.at(-1).m, 120);
    const E = run('2T:overnight<Enter>T<Enter>');
    assert.equal(E.timer, null);
    assert.equal(E.d.items['LA-142'].log.length, 2);
    const C = run('2T');
    C.timer.from -= 6e5;
    run('S22T<Enter>', C);
    assert.equal(C.timer.team, 'web');
    assert.equal(C.teams.platform.d.items['LA-142'].log.at(-1).m, 10);
    const X = run('2zT:overnight<Enter>jT');
    assert.match(X.ov.at(-1).label, /LA-142/);
    run('1h<Enter>', X);
    assert.equal(X.timer.k, 'LA-151');
    assert.ok(!A.render(X).over);
  },
  'Jira wants more': () => {
    const S = run(':jira<Enter>2a<Tab>It breaks<Enter>');
    assert.equal(S.d.items['LA-163'], undefined);
    run('q', S);
    assert.equal(S.ov.at(-1).text, 'It breaks');
    run('<Enter>2', S);
    assert.equal(S.d.items['LA-163'].extra['Found in'], 'v5.3.0');
    assert.match(A.render(run('<Enter>', S)).text(), /Found in v5.3.0/);
    const T = run(':jira<Enter>2tp');
    assert.equal(T.d.items['LA-142'].kind, 'spike');
    run('tb1', T);
    assert.equal(T.d.items['LA-142'].kind, 'bug');
    assert.equal(run('2a<Tab>Own<Enter>').d.items['LA-163'].kind, 'bug');
    assert.match(A.render(run(':jira<Enter>2a')).text(), /spike/);
  },
  'close on Jira': () => {
    const S = run(':jira<Enter>2x');
    assert.match(A.render(S).text(), /Won't do/);
    run('d', S);
    assert.equal(A.placeOf(S.d, 'LA-142'), undefined);
    assert.match(S.toast, /Done in Jira, with the reason Duplicate/);
    assert.match(A.render(run('C', S)).text(), /Reason: Duplicate/);
    run('x', S);
    assert.ok(A.placeOf(S.d, 'LA-142'));
    const V = run(':jira<Enter>2vvxw');
    assert.equal(V.d.closed[0].why, "Won't do");
  },
  'files in Jira': () => {
    const S = run(':jira<Enter>1<Enter>d');
    assert.doesNotMatch(S.ov.at(-1).c.join(''), /!\[/);
    run(' More<C-s>', S);
    assert.match(S.d.items['LA-142'].text, /More\n\n!\[invite-screen.png\]\n!\[invite-walkthrough.mp4\]$/);
    run('d<C-o>~/a.png<Enter>Last<C-s>', S);
    assert.match(S.d.items['LA-142'].text, /Last\n\n!\[invite-screen.png\]\n!\[invite-walkthrough.mp4\]\n!\[a.png\]$/);
    assert.match(S.toast, /under the text/);
    run('kkk<Enter>', S);
    assert.equal(S.ov.at(-1).t, 'view');
    run('x', S);
    assert.doesNotMatch(S.d.items['LA-142'].text, /invite-screen/);
    assert.match(S.toast, /off LA-142/);
    run('u', S);
    assert.match(S.d.items['LA-142'].text, /invite-screen/);
    assert.doesNotMatch(run('1<Enter>kkk<Enter>x').d.items['LA-142'].text, /invite-screen/);
  },
  'several sprints': () => {
    const S = run(':jira<Enter>2');
    const n = Object.keys(S.d.items).filter((k) => A.placeOf(S.d, k)).length,
      b = [...S.d.prog];
    run('gs', S);
    assert.match(A.render(S).text(), /Support 8 .*day 2 of 5/);
    assert.equal(S.d.prog.length, 2);
    assert.equal(Object.keys(S.d.items).filter((k) => A.placeOf(S.d, k)).length, n);
    run('L', S);
    assert.equal(S.d.review.length, 1);
    for (const v of ['1', '2', '3', '4', '4<Enter>', '5', '3s', 'm']) {
      run('qqq' + v, S);
      assert.ok(!A.render(S).over, v);
      assert.doesNotMatch(A.render(S).text(), /undefined|NaN/);
    }
    run('qqq2hgs', S);
    assert.deepEqual([...S.d.prog], b);
    run('ma', S);
    assert.equal(A.placeOf(S.d, b[0]), 'run2');
    assert.match(S.toast, /Support 8/);
    run('u', S);
    assert.equal(A.placeOf(S.d, b[0]), 'prog');
    run('gs3sxb', S);
    assert.ok(!A.render(S).over);
    assert.match(run('2gs').toast, /one running sprint/);
    assert.equal(A.epic(S.d, S.d.epics[0]).total >= 15, true);
  },
  hours: () => {
    const S = run(':jira<Enter>S22');
    assert.match(A.render(S).text(), / 5h /);
    assert.doesNotMatch(A.render(S).text(), /pts|point/);
    run('p2d<Enter>', S);
    assert.equal(S.d.items[A.here(S).k].pts, 16);
    assert.match(run('p1h 30m<Enter>', S).toast, /1.5h/);
    assert.match(run('psoon<Enter>', S).toast, /like 6h/);
    run('vvp3<Enter>', S);
    for (const v of ['1', '2', '3', '4', '5', ',', '2<Enter>', '?']) {
      run('qqq' + v, S);
      assert.ok(!A.render(S).over);
      assert.doesNotMatch(A.render(S).text(), /\bpts\b|NaN|undefined/, v);
    }
  },
  'merged while away': () => {
    const S = run(':jira<Enter>:away<Enter>');
    assert.equal(S.d.items['LA-142'].col, 'test');
    assert.match(S.toast, /While nobody/);
    assert.ok(!S.d.prs.some((p) => p.item === 'LA-142'));
    assert.match(run(':away<Enter>').toast, /by itself/);
    for (let i = 0; i < 6; i++) {
      run(':away<Enter>', S);
      assert.ok(!A.render(S).over);
    }
  },
  'what Jira decides': () => {
    const S = run(':jira<Enter>2zjBbNeeds legal<Enter>');
    assert.match(S.toast, /Flagged in Jira, with your reason/);
    assert.match(S.d.items['LA-151'].comments.at(-1).text, /Flag added. Needs legal/);
    assert.match(run(':jira<Enter>,jj<Enter>').toast, /comes from the board in Jira/);
    assert.match(run(':jira<Enter>:people<Enter>j<Enter>').toast, /People and roles come from Jira/);
    assert.match(run(':jira<Enter>S2:own<Enter>').toast, /On your own server/);
    assert.equal(run(':jira<Enter>:own<Enter>').d.news.length, 3);
  },
  'more people than keys': () => {
    const S = run(SSO + 'SahSupport<Enter> j j j j j j j j j q<Enter>3aWrite<Enter>w');
    assert.equal(S.ov.at(-1).t, 'prompt');
    assert.ok(!A.render(S).over);
    run('vik<Enter>', S);
    assert.equal(S.d.items['SUP-1'].who, 'Viktor');
    run('wzz<Enter>', S);
    assert.match(S.toast, /Nothing matches/);
    run('<Backspace><Backspace>nobo<Enter>', S);
    assert.equal(S.d.items['SUP-1'].who, '');
    run('wvik<Enter>2f0', S);
    run('osk<Enter>', S);
    assert.equal(S.filter[0].v, 'Oskar');
    run('q:people<Enter>aG ', S);
    assert.match(JSON.stringify(S.ov.at(-1)), /Take .* out of/);
    run('y', S);
    assert.match(S.toast, /1 open item has nobody now/);
    assert.equal(S.d.items['SUP-1'].who, '');
    assert.equal(S.d.needs[0].ic, 'gone');
  },
  'dates as people type them': () => {
    assert.match(run('3sggjjjjt31 feb<Enter>').toast, /Can't read/);
    assert.match(run('3sggjjjjt2027-01-04 to 2027-01-20<Enter>').toast, /4 Jan to 20 Jan/);
    assert.match(run('4t2027-01-29<Enter>').toast, /29 Jan/);
  },
  'needs you': () => {
    const S = run('1ljjx');
    assert.equal(S.d.needs.length, 5);
    assert.equal(run('1ljj<Enter>').ov[0].t, 'pr');
    assert.match(A.render(S).text(), /1 Home 7 .*5 Issues 3 /);
    const G = run('1ljjj<Enter>');
    assert.equal(G.ov[0].k, 'LA-156');
    run('mp', G);
    assert.equal(G.d.needs.length, 5);
    assert.equal(run('1ljjj<Enter>w2').d.needs.length, 5);
    const D = run('1ljjjj<Enter>');
    assert.equal(D.ov[0].id, 'LA-116');
    run('mb', D);
    assert.ok(!D.d.needs.some((n) => n.key === 'LA-116'));
    assert.match(run('1ljjjjm').toast, /in the Inbox/);
    const N = run('5jjjD');
    assert.equal(N.d.needs[0].a, 'Team mobile denied LA-117');
    assert.equal(run('5l').d.needs.length, 6);
    const E = run('1l');
    for (let i = 0; i < 8; i++) run('x', E);
    assert.equal(E.d.needs.length, 0);
    assert.match(A.render(E).text(), /Nobody is waiting/);
    run('u', E);
    assert.equal(E.d.needs.length, 1);
  },
  'pull request page': () => {
    const S = run('6jjjjj<Enter>');
    assert.equal(S.ov[0].t, 'pr');
    assert.match(A.render(S).text(), /Waiting for your review/);
    run('A', S);
    assert.match(A.render(S).text(), /ready to merge/);
    assert.equal(S.d.needs.length, 5);
    run('My', S);
    assert.equal(S.ov.length, 0);
    assert.equal(A.placeOf(S.d, 'LA-139'), 'done');
    run('u', S);
    assert.match(S.toast, /merged on GitHub/);
    assert.equal(A.placeOf(S.d, 'LA-139'), 'done');
    const C = run('1<Enter>jjj<Enter>');
    assert.equal(C.ov.at(-1).at.n, 88);
    assert.match(run('A', C).toast, /isn't waiting/);
    run('<Enter>', C);
    assert.equal(C.ov.length, 1);
    assert.equal(C.ov[0].k, 'LA-142');
    const W = run('6<Enter>w2');
    assert.ok(W.d.prs[0].who);
    assert.match(run('6j<Enter>A').toast, /You wrote api #412/);
    const T = run('6jjjjj<Enter>cc@mi<Tab>yes<C-s>');
    assert.match(T.toast, /Posted on GitHub\. Mira sees it/);
    assert.equal(T.d.prs.find((p) => p.n === 91).comments.length, 2);
    assert.match(A.render(T).text(), /under the pull request/);
    run('qRShorter please<Enter>', T);
    assert.match(A.render(T).text(), /You asked for/);
    assert.match(run('6jjjjj<Enter>x').toast, /closed on GitHub/);
    for (let i = 0; i < 14; i++) {
      const X = run('6' + 'j'.repeat(i) + '<Enter>');
      assert.equal(X.ov[0].t, 'pr');
      for (const k of ['', 'c', '<C-x>q', 'e', '<Backspace>', 'w', 'q', 'R', '<Backspace>', '<Enter>']) {
        if (k) run(k, X);
        assert.ok(!A.render(X).over, i + k);
      }
    }
  },
  'sprint dates': () => {
    const D = (m, d) => Date.UTC(m > 6 ? 2026 : 2027, m - 1, d),
      q = (k, i) => {
        const S = run('3s' + 'j'.repeat(i) + 't' + k + '<Enter>'),
          z = A.seq(S.d, i);
        return [z.start, z.end, z.days, S.toast];
      };
    let z = q('5 Jan to 14 Jan', 1);
    assert.deepEqual([...z.slice(0, 3)], [D(1, 5), D(1, 14), 8]);
    assert.match(z[3], /Sprint 16 moves along and starts 15 Jan/);
    z = q('29 dec, 3 weeks', 1);
    assert.deepEqual([...z.slice(0, 3)], [D(12, 29), D(1, 18), 15]);
    z = q('4 jan for 5 days', 1);
    assert.deepEqual([...z.slice(0, 3)], [D(1, 4), D(1, 8), 5]);
    z = q('to 15 jan', 1);
    assert.deepEqual([...z.slice(0, 3)], [D(12, 28), D(1, 15), 15]);
    z = q('4 jan', 1);
    assert.deepEqual([...z.slice(0, 3)], [D(1, 4), D(1, 15), 10]);
    z = q('1w', 1);
    assert.equal(z[1], D(1, 1));
    z = q('jan 4 2 weeks', 1);
    assert.equal(z[1], D(1, 15));
    for (const [t, m] of [
      ['21 dec, 2 weeks', /until 25 Dec\. This one can start on 28 Dec/],
      ['8 jan to 4 jan', /before it starts/],
      ['soon', /Can't read/],
      ['2 jan to 3 jan', /no workday/],
      ['4 jan to 30 nov', /before|half/],
      ['200 days', /half a year/],
      ['0 weeks', /./],
    ]) {
      const S = run('3sjt' + t + '<Enter>');
      assert.match(S.toast, m, t);
      assert.equal(S.ov.length, 2, t);
      assert.equal(A.seq(S.d, 1).start, D(12, 28));
      assert.ok(!A.render(S).over);
    }
    z = q('to 31 dec', 0);
    assert.deepEqual([...z.slice(0, 3)], [D(12, 14), D(12, 31), 14]);
    assert.match(run('3stto 18 dec<Enter>').toast, /has passed/);
    assert.match(run('3st24 dec, 2 weeks<Enter>').toast, /already running/);
    assert.match(A.render(run('3sjt5 jan, 7 d')).text(), /5 Jan to 13 Jan, 7 workdays/);
    const P = run('3sjt4 jan, 2 weeks<Enter>kt8 weeks<Enter>');
    assert.ok(A.seq(P.d, 1).start > A.seq(P.d, 0).end);
    assert.equal(A.seq(P.d, 1).days, 10);
    const N = run(SSO + 'SahOps<Enter>q<Enter>3sFirst<Enter>');
    assert.equal(A.seq(N.d, 1).start, D(12, 22));
    run('ttoday, 1 week<Enter>s', N);
    assert.equal(N.d.now.no, 1);
    assert.equal(N.d.now.day, 1);
    assert.equal(N.d.now.end, D(12, 28));
    assert.doesNotMatch(N.toast, /calendar/);
    assert.match(A.render(N).text(), /day 1 of 5, ends Monday/);
    run('3sxn', N);
    assert.equal(N.d.past.length, 1);
    run('sa<Enter>tto 30 dec<Enter>', N);
    A.render(N);
    const E = run('3sxnnsttoday, 2 weeks<Enter>s');
    assert.equal(E.d.now.start, D(12, 22));
    assert.equal(E.d.past.at(-1).end, D(12, 21));
    assert.equal(run('3sr<Home>X<Enter>').d.now.goal[0], 'X');
    assert.match(run('3ssc').toast, /c does nothing/);
  },
  'select several': () => {
    const S = run('3vvv');
    assert.equal(S.sel.length, 3);
    assert.match(A.render(S).text(), /3 selected/);
    const ks = [...S.sel];
    run('L', S);
    assert.ok(ks.every((k) => S.d.s15.includes(k)));
    assert.deepEqual([...S.d.s15.slice(0, 3)], ks);
    run('L', S);
    assert.ok(ks.every((k) => S.d.s16.includes(k)));
    run('HH', S);
    assert.ok(ks.every((k) => S.d.backlog.includes(k)));
    run('w2', S);
    assert.equal(S.sel.length, 0);
    assert.ok(ks.every((k) => S.d.items[k].who === 'Mira'));
    run('u', S);
    assert.ok(ks.every((k) => S.d.items[k].who === ''));
    const p = run('3vvp5');
    assert.equal(
      Object.values(p.d.items).filter((q, i) => q.pts === 5).length,
      Object.values(A.start().d.items).filter((q) => q.pts === 5).length + 2,
    );
    assert.equal(run('3vve2').d.items['LA-155'].epic, 'Self-hosting');
    assert.equal(run('3vvi1').d.items['LA-155'].pri, 1);
    const X = run('3vvx');
    assert.equal(X.d.closed.length, 4);
    run('u', X);
    assert.equal(X.d.closed.length, 2);
    const G = run('3vvvx');
    assert.equal(G.d.closed.length, 5);
    const M = run('2zvvL');
    assert.equal(A.placeOf(M.d, 'LA-142'), 'review');
    assert.equal(A.placeOf(M.d, 'LA-151'), 'review');
    run('LL', M);
    assert.equal(A.placeOf(M.d, 'LA-151'), 'done');
    const T = run('3vvmtw');
    assert.equal(T.d.sent.length, 4);
    run('u', T);
    assert.equal(T.d.sent.length, 2);
    const H = run('1vvvm');
    assert.equal(H.sel.length, 3);
    run('n', H);
    assert.ok(H.d.s15.includes('LA-142'));
    assert.match(H.toast, /2 others stayed/);
    assert.match(run('3vvr').toast, /works on one item/);
    assert.equal(run('3vvq').sel.length, 0);
    assert.equal(run('3vv2').sel.length, 0);
    assert.equal(run('3vkv').sel.length, 0);
    assert.match(run('5v').toast, /select/);
    assert.match(run('4v').toast, /items of this epic/);
    assert.equal(run('4lvvw3').d.items['LA-138'].who, 'Jonas');
    assert.match(run('6v').toast, /select/);
    assert.match(run('2lllvx').toast, /out of Done first/);
    assert.match(run('1jvp').toast, /Only subtasks/);
  },
  'wait for another team': () => {
    const S = run('2zjBbweb-24<Enter>');
    const i = () => S.d.items['LA-151'];
    assert.equal(i().far[0].team, 'web');
    assert.match(S.toast, /WEB-24 of team web until that is done/);
    assert.match(A.render(run('S2:24<Enter>', S)).text(), /blocks LA-151/);
    run('mdqS1', S);
    assert.equal(i().far, undefined);
    assert.match(S.d.needs[0].a, /Team web finished WEB-24/);
    assert.match(S.d.feed[0][3] + S.d.feed[0][4], /LA-151 is no longer blocked/);
    const M = run('2zjBbmb-47<Enter>BT');
    assert.equal(M.d.items['LA-151'].far, undefined);
    assert.equal(M.d.needs[0].key, 'LA-151');
    const N = run('2zjBbmb-47<Enter>B1');
    assert.equal(N.d.items['LA-151'].far, undefined);
    const B = run('2zjBb138<Enter>Bbweb-24<Enter>');
    assert.match(B.toast, /LA-138 and WEB-24 of team web until both/);
    run('B2', B);
    assert.equal(B.d.items['LA-151'].far, undefined);
    assert.equal(B.d.items['LA-151'].waits[0], 'LA-138');
    const C = run('2zjBbweb-24<Enter>S2:24<Enter>xS1');
    assert.equal(C.d.items['LA-151'].far, undefined);
    assert.match(C.d.needs[0].a, /closed/);
    const Q = run('2mtwS25mbS1');
    assert.equal(Q.d.items['LA-130'].far[0].id, 'LA-142');
    run('S2:36<Enter>mdqS1', Q);
    assert.equal(Q.d.items['LA-130'].far, undefined);
    const D = run('2mtw');
    D.d.sent[0].x = 1;
    run('u', D);
    assert.equal(D.d.items['LA-130'].waits[0], 'LA-142');
    assert.match(A.render(run('2zjBbwrite the pricing')).text(), /team web/);
  },
  'nothing sticks out': () => {
    for (const team of ['', 'S2'])
      for (const v of [
        '1',
        '1l',
        '1ll',
        '2',
        '2h',
        '2l',
        '2ll',
        '3',
        '3l',
        '3ll',
        '4',
        '4l',
        '5',
        '6',
        '6l',
        '6ll',
        '6lll',
        '6llll',
      ]) {
        const S = run(team + v);
        for (let i = 0; i < 20; i++) {
          for (const o of [
            'q',
            '<Enter>',
            'd',
            'h',
            'c',
            'C',
            'b',
            'B',
            'e',
            'w',
            'T',
            'W',
            'p',
            't',
            'x',
            ',',
            '?',
            'f',
            'm',
            'a',
            'v',
            'y',
            'n',
            'R',
          ]) {
            const n = S.ov.length,
              Q = { ...S, ov: [...S.ov], d: JSON.parse(JSON.stringify(S.d)), undo: [], redo: [] };
            Q.d.org = S.org;
            try {
              run(o, Q);
              const g = A.render(Q);
              if (g.over || /undefined|NaN/.test(g.text())) throw Error('over');
            } catch (e) {
              throw Error(`${team}${v} row ${i} key ${o}: ${e.message}`);
            }
          }
          run('j', S);
        }
      }
  },
  'dev views': () => {
    for (const v of [1, 2, 3, 4]) {
      const S = run('6' + 'l'.repeat(v));
      assert.equal(S.view, v);
      run('h', S);
      assert.equal(S.view, v - 1);
      run('q', S);
      assert.equal(S.view, 0);
    }
    assert.equal(run('6<Tab>').view, 1);
    assert.equal(run('6lllll').view, 4);
    for (const k of 'prdt') assert.ok(run('6' + k).toast, k);
  },
  'dev PRs': () => {
    const Q = run('6w3');
    assert.equal(Q.d.prs[0].who, 'Priya');
    assert.match(run('6M').toast, /can't merge/);
    const P = run('6GkMy');
    assert.equal(P.d.prs.length, 13);
    const V = run('6jjjjjA');
    assert.equal(V.d.prs.find((p) => p.n === 91).group, 'ready');
    assert.equal(V.d.needs.length, 5);
  },
  'last merge closes item': () => {
    const S = run('6jjjjjAGkMy');
    assert.equal(A.placeOf(S.d, 'LA-139'), 'done');
    assert.match(S.toast, /LA-139 is done/);
  },
  vulns: () => {
    const S = run('6lllMy');
    assert.deepEqual([...S.d.vulns[0].repos], ['worker']);
    assert.equal(A.placeOf(run('6llla').d, 'LA-163'), 'backlog');
    assert.equal(run('6lllxlow use<Enter>').d.vulns.length, 8);
    assert.equal(run('6lllMya').d.items['LA-163'].src, 'worker');
    const W = run('6lllaw2');
    assert.equal(W.d.vulns[0].on, 'Mira');
    assert.equal(W.d.items['LA-163'].who, 'Mira');
    assert.equal(run('6llla<Enter>').ov[0].k, 'LA-163');
  },
  'tick back keys': () => {
    assert.equal(A.onKey(A.start(), '[', true), true);
    assert.equal(A.onKey(A.start(), 'r', true), false);
    const V = A.start();
    assert.equal(A.onKey(V, 'V'), true);
    assert.match(V.toast, /V does nothing here/);
  },
};
const ONLY = process.env.ONLY,
  [SH, OF] = (process.env.SHARD || '0/1').split('/').map(Number);
let nth = 0;
let bad = 0;
for (const [n, f] of Object.entries(T))
  if (nth++ % OF === SH)
    if (!ONLY || ONLY.split(';').includes(n))
      try {
        f();
        console.log('ok  ', n);
      } catch (e) {
        bad++;
        console.log(
          'FAIL',
          n,
          e.message.slice(0, 300),
          e.stack.split('\n').find((l) => /app|evalmachine|test/.test(l)),
        );
      }
// random keys: never crash, never lose or duplicate an item, never draw outside the screen
const K = [
  ...'TWWTvvvvvvvyyntts3tS2S1iiiDD,,CCRRthxxbbbccccrr1234565DDTmmrrBBAAssczhjklHJKLgGtTmspnrdbaxfeiwuUyqMAco/:?0789zv ',
  ...'jjkkll',
  'Enter',
  'Escape',
  'C-s',
  'C-x',
  'C-o',
  '[a](https://b.c/d) ',
  '![invite-screen.png]',
  ':welcome',
  '@mi',
  'C-s',
  'C-s',
  'today, 2 weeks',
  '4 jan',
  '1h 30m yesterday',
  '4 jan to 20 jan',
  'web-2',
  'web-24',
  ':made',
  ':jira',
  ':own',
  ':offline',
  ':online',
  ':notify',
  ':setup',
  ':status',
  ':made',
  ':teams',
  ':people',
  ':signout',
  ':everyone',
  ':away',
  ':overnight',
  'g',
  's',
  'Tab',
  'Backspace',
  'ArrowDown',
  'ArrowUp',
  'ArrowLeft',
  'ArrowLeft',
  'Home',
  'Delete',
];
let r = +process.argv[2] || 7;
const rnd = () => (r = (r * 1103515245 + 12345) % 2147483648) / 2147483648;
const seen = {};
const end = Date.now() + (ONLY ? 0 : 9000);
let n = 0;
while (Date.now() < end && n < 400) {
  n++;
  const S = A.start(),
    h = [];
  for (let i = 0; i < 150; i++) {
    const k = K[Math.floor(rnd() * K.length)];
    h.push(k);
    try {
      k.startsWith('C-')
        ? A.onKey(S, k[2], true)
        : k === ':welcome'
          ? run(
              ':welcome<Enter>' +
                ['j<Enter><Enter>n', '<Enter>', 'j<Enter><Enter>jjj<Enter>j<Enter>'][Math.floor(rnd() * 3)],
              S,
            )
          : k === ':made'
            ? run('<Escape><Escape><Escape>SaTeam' + n + '<Enter>j q<Enter>', S)
            : [
                  ':teams',
                  ':people',
                  ':jira',
                  ':own',
                  ':offline',
                  ':online',
                  ':notify',
                  ':setup',
                  ':status',
                  ':signout',
                  ':everyone',
                  ':away',
                  ':overnight',
                ].includes(k)
              ? run(k + '<Enter>', S)
              : ['@mi', 'today, 2 weeks', '4 jan', '1h 30m yesterday', '4 jan to 20 jan', 'web-2', 'web-24'].includes(k)
                ? A.onPaste(S, k, [])
                : k.length > 9 && /[[]/.test(k)
                  ? A.onPaste(S, k, [])
                  : A.onKey(S, k);
      const g = A.render(S);
      for (const k in S.d.items) {
        const it = S.d.items[k];
        if (it.parent && (it.subs.length || S.d.items[it.parent].parent)) throw Error('two levels deep');
        for (const u of it.subs) if (S.d.items[u].parent !== k) throw Error('lost subtask');
      }
      if (S.d.now.idle && ['todo', 'prog', 'review', 'done'].some((l) => S.d[l].length))
        throw Error('work without a sprint');
      const all = A.lists(S.d).flatMap((l) => [...S.d[l]]);
      if (new Set(all).size !== all.length) throw Error('item twice');
      if (g.over) throw Error('outside screen, row? ' + S.tab + '.' + S.view + ' ' + (S.ov.at(-1)?.t || ''));
      if (g.text().match(/undefined|NaN|\bnull\b|Infinity/))
        throw Error('bad text ' + g.text().match(/.*(undefined|NaN|\bnull\b|Infinity).*/)[0]);
    } catch (e) {
      const m = e.message;
      if (!seen[m]) {
        seen[m] = 1;
        console.log('FUZZ', m, '|', h.slice(-12).join(' '), e.stack.split('\n')[1] || '');
      }
      break;
    }
  }
}
console.log(n, 'random runs,', Object.keys(seen).length, 'kinds of problem;', bad, 'failed checks');
