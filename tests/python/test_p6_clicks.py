"""P6.4: clicks only where the hardware clicks (D-032, amended by P6.4a/b).

Every case is rendered with its events at 0, 1/8, 1/4 and 3/8 of a cycle of the sine;
criteria hold at every phase (P6.4a: unshifted, every event fell on a zero crossing,
the most favourable case).
- An instantaneous VCA open/close (the "whack" of S3 2-9) is detected at both edges.
- RELEASE switch off gives the minimal release with "no audible whack" [S3 2-9]: at
  least 20 dB below the instantaneous close at the same phase and pitch.
- With every segment at knob 2 or slower, including retriggers from the current level:
  every detection lies within 1 ms of an envelope segment boundary (the slope corners the
  CEM3310 circuit has too: no clicks anywhere else), at least 20 dB below the
  instantaneous close at the same phase, and at most -50 dB re programme.
- The fastest attack (knob 0) may click (PLAN Phase 6); it is reported, not bounded."""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import env_click_report  # noqa: E402

WHACK_MARGIN_DB = 20.0
SMOOTH_MAX_DB = -50.0
BOUNDARY_MS = 1.0
SMOOTH = ("moderate", "retrigger_in_release", "retrigger_in_attack")


def test_clicks_only_where_the_hardware_clicks():
    r = env_click_report.report()
    (ROOT / "reports" / "env-clicks.json").write_text(json.dumps(r, indent=2) + "\n", encoding="utf-8",
                                                      newline="\n")
    c = r["cases"]
    for f0 in env_click_report.F0S:
        k = f"{f0:g}"
        for ph in range(env_click_report.PHASES):
            whack = c[f"instant_gate_{k}"]["phases"][ph]
            near = [x for x in whack["clicks"] if x["from_boundary_ms"] <= BOUNDARY_MS]
            assert len(near) >= 2, (k, ph, whack)
            w = whack["worst_re_programme_db"]
            rel = c[f"release_switch_off_{k}"]["phases"][ph]["worst_re_programme_db"]
            assert rel <= w - WHACK_MARGIN_DB, ("release off", k, ph, rel, w)
            for case in SMOOTH:
                p = c[f"{case}_{k}"]["phases"][ph]
                for x in p["clicks"]:
                    assert x["from_boundary_ms"] <= BOUNDARY_MS, (case, k, ph, x)
                assert p["worst_re_programme_db"] <= w - WHACK_MARGIN_DB, (case, k, ph, p, w)
                assert p["worst_re_programme_db"] <= SMOOTH_MAX_DB, (case, k, ph, p)
