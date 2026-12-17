import test from "node:test";
import assert from "node:assert/strict";
import {
  initial,
  ledger,
  alerts,
  reservation,
  estimate,
  restrict,
  Requests,
  profileId,
} from "../apps/ui/src/routing.ts";
test("subscription overrides cannot enable restricted features", () => {
  const c = initial("plan");
  assert.notEqual(profileId({ ...c, account: 1 }), profileId({ ...c, account: 2 }));
  const p = restrict("plan", {
    ...c.profile,
    video: true,
    system: true,
    audioIn: true,
    computer: true,
    sampling: true,
    costOut: 7,
  });
  assert.ok(!p.video && !p.system && !p.audioIn && !p.computer && !p.sampling);
  assert.equal(p.costOut, null);
  assert.equal(reservation(c, ["1"], ledger()), 0);
});
test("budget estimation handles unknown prices and all three periods", () => {
  const c = initial("openai");
  const l = ledger();
  assert.throws(() => reservation(c, ["1"], l));
  assert.equal(estimate(c.profile, 20, 10), null);
  c.profile.context = 4096;
  c.profile.costIn = 1;
  c.profile.costOut = 3;
  assert.equal(estimate(c.profile, 1000, 1000), 0.004);
  assert.equal(reservation(c, ["2"], l), 0.007168);
  for (const i of [0, 1, 2]) {
    const spend = ledger();
    spend.totals[i] = 1.999;
    assert.throws(() => reservation(c, ["2", "2", "2"], spend));
  }
  assert.match(alerts([0.51, 0.85, 1], ["1", "1", "1"]), /50%.*80%.*100%/);
  const spent = ledger(undefined, new Date(2026, 11, 29));
  spent.totals = [1, 2, 3];
  assert.deepEqual(ledger(spent, new Date(2026, 11, 30)).totals, [1, 0, 3]);
  assert.deepEqual(ledger(spent, new Date(2027, 0, 1)).totals, [1, 0, 0]);
});
test("a stale response cannot populate the next provider panel", () => {
  const requests = new Requests();
  const old = requests.next();
  const next = requests.next();
  assert.equal(requests.accepts(old), false);
  assert.equal(requests.accepts(next), true);
});
