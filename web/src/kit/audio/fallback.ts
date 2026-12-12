// P13.4: automatic quality fallback. When the worklet's CPU meter (P10.5) stays over
// budget, apply the instrument's cheaper settings (InstrumentDef.settings.lower; for
// Fivefold 4x -> 2x filter oversampling, about 28 % less, D-043). One way only: the user
// can raise it again in Settings, and the governor will step in again if it overloads.
//
// Over budget means, for `reports` meter reports in a row (each covers 0.5 s):
// - mean load above `budget` (default 0.7 of the audio time), or
// - a quantum that took longer than its own duration (peak > 1: an audible dropout)
//   while the mean load is at least `lateFloor` (default 0.5). The engine's cost per
//   quantum is nearly constant (worst quantum about 1.9x the mean, D-051), so a late
//   quantum at a lower mean is the host pausing the audio thread, which a lower
//   quality would not prevent (P13.4a).

import type { MeterReport } from "../worklet/processor";
import { instrument } from "../instrument";

export interface GovernorOptions {
  budget?: number;
  reports?: number;
  lateFloor?: number;
  onFallback?: (m: MeterReport) => void;
}

export class QualityGovernor<S> {
  private over = 0;
  private busy = false;
  private readonly budget: number;
  private readonly reports: number;
  private readonly lateFloor: number;

  constructor(
    private readonly current: () => S,
    private readonly apply: (s: S) => Promise<void>,
    private readonly opts: GovernorOptions = {},
  ) {
    this.budget = opts.budget ?? 0.7;
    this.reports = opts.reports ?? 2;
    this.lateFloor = opts.lateFloor ?? 0.5;
  }

  observe(m: MeterReport): void {
    const s = this.current();
    const lower = instrument<S>().settings.lower?.(s);
    if (this.busy || lower === undefined) {
      this.over = 0;
      return;
    }
    const over = m.load > this.budget || (m.peak > 1 && m.load >= this.lateFloor);
    this.over = over ? this.over + 1 : 0;
    if (this.over < this.reports) return;
    this.over = 0;
    this.busy = true;
    void this.apply(lower).finally(() => {
      this.busy = false;
      this.opts.onFallback?.(m);
    });
  }
}
