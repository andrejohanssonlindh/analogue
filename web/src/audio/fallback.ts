// P13.4: automatic quality fallback. When the worklet's CPU meter (P10.5) stays over
// budget, drop the filter oversampling from 4x (High) to 2x (Standard), which costs
// about 28 % less (D-043: 7.36x vs 10.26x real time native). One way only: the user can
// set High again in Settings, and the governor will step in again if it overloads.
//
// Over budget means, for `reports` meter reports in a row (each covers 0.5 s):
// - mean load above `budget` (default 0.7 of the audio time), or
// - a quantum that took longer than its own duration (peak > 1: an audible dropout)
//   while the mean load is at least `lateFloor` (default 0.5). The engine's cost per
//   quantum is nearly constant (worst quantum about 1.9x the mean, D-051), so a late
//   quantum at a lower mean is the host pausing the audio thread, which a lower
//   quality would not prevent (P13.4a).

import type { MeterReport } from "../worklet/processor";
import type { Settings } from "./synth";

export interface GovernorOptions {
  budget?: number;
  reports?: number;
  lateFloor?: number;
  onFallback?: (m: MeterReport) => void;
}

export class QualityGovernor {
  private over = 0;
  private busy = false;
  private readonly budget: number;
  private readonly reports: number;
  private readonly lateFloor: number;

  constructor(
    private readonly current: () => Settings,
    private readonly apply: (s: Settings) => Promise<void>,
    private readonly opts: GovernorOptions = {},
  ) {
    this.budget = opts.budget ?? 0.7;
    this.reports = opts.reports ?? 2;
    this.lateFloor = opts.lateFloor ?? 0.5;
  }

  observe(m: MeterReport): void {
    const s = this.current();
    if (this.busy || s.quality !== 4) {
      this.over = 0;
      return;
    }
    const over = m.load > this.budget || (m.peak > 1 && m.load >= this.lateFloor);
    this.over = over ? this.over + 1 : 0;
    if (this.over < this.reports) return;
    this.over = 0;
    this.busy = true;
    void this.apply({ ...s, quality: 2 }).finally(() => {
      this.busy = false;
      this.opts.onFallback?.(m);
    });
  }
}
