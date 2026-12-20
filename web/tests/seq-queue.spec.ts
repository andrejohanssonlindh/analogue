// DK14.11 / DK14.12 (D-202): on one frame, a sequencer's parameter and cable changes reach
// an engine before its notes and actions, whichever sequencer sent them and whenever in
// the block they were queued: a section's sound (SUPPER) and a step's lock (RECIPE) are
// heard by the note on that frame. In Node, through Dests and the EventQueue as the host
// runs them (sequencers first, then Dests.end()).
import { expect, test } from "@playwright/test";
import { Dests, EventQueue } from "../src/kit/seq/dests";

const SET = 1;
const NOTE_ON = 2;
const ACTION = 4;
const CABLE = 6;
const F = 64;

function kinds(q: EventQueue, slot: number): [number, number][] {
  const out = new Int32Array(64);
  const n = q.select(slot, out);
  return [...out.slice(0, n)].map((i) => [q.frame[i], q.kind[i]]);
}

test("a song's set on a knob RECIPE locks comes before a note on the same frame", () => {
  const q = new EventQueue();
  const d = new Dests(q, () => 0.1);
  const dest = { slot: 0, param: 3, min: 0, max: 1 };
  // Block 1: RECIPE locks the knob, then lets go (the knob stays in the table this block).
  d.begin();
  d.lock(18, dest, 0, 0.9);
  d.end();
  q.n = 0;
  d.begin();
  d.unlock(18, dest, 0);
  // Block 2: RECIPE's note on F (RECIPE runs first here, as a loop would order it), then
  // the song's set on F.
  d.note(0, F, 60, 100);
  d.set(0, F, 3, 0.5);
  d.end();
  const ev = kinds(q, 0).filter(([f]) => f === F);
  expect(ev.map(([, k]) => k)).toEqual([SET, NOTE_ON]);
});

test("on one frame, sets and cables come before notes and actions; frames stay in order, and so do sets among themselves", () => {
  const q = new EventQueue();
  q.push(0, F, NOTE_ON, 60, 100);
  q.push(0, F, ACTION, 2, 0);
  q.push(0, F, SET, 1, 0.25);
  q.push(0, F - 1, NOTE_ON, 61, 100);
  q.push(0, F, CABLE, 0, 1);
  q.push(0, F, SET, 1, 0.75);
  q.push(1, F, SET, 1, 0.5);
  const out = new Int32Array(16);
  const n = q.select(0, out);
  const ev = [...out.slice(0, n)].map((i) => [q.frame[i], q.kind[i], q.b[i]]);
  expect(ev).toEqual([
    [F - 1, NOTE_ON, 100],
    [F, SET, 0.25],
    [F, CABLE, 1],
    [F, SET, 0.75],
    [F, NOTE_ON, 100],
    [F, ACTION, 0],
  ]);
});
