"""P6.4: clicks only where the hardware clicks (D-032).

- An instantaneous VCA open/close (the "whack" of S3 2-9) is detected at both edges.
- RELEASE switch off gives the minimal release with "no audible whack" [S3 2-9]: every
  detection at least 20 dB below the instantaneous close at the same pitch. (An absolute
  bound of -45 dB re programme was tried first and is not used: the level follows from
  the 1.5 ms minimum release of D-006, and 880 Hz measures -42.2 dB; see D-032.)
- With every segment at knob 2 or slower, including retriggers from the current level,
  nothing exceeds -55 dB re programme (envelope slope corners, which the circuit has too).
- The fastest attack (knob 0) may click (PLAN Phase 6); it is reported, not bounded."""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import env_click_report  # noqa: E402

WHACK_MARGIN_DB = 20.0
SMOOTH_MAX_DB = -55.0


def test_clicks_only_where_the_hardware_clicks():
    r = env_click_report.report()
    (ROOT / "reports" / "env-clicks.json").write_text(json.dumps(r, indent=2) + "\n", encoding="utf-8",
                                                      newline="\n")
    c = r["cases"]
    for f0 in env_click_report.F0S:
        k = f"{f0:g}"
        whack = c[f"instant_gate_{k}"]
        times = [x["time_s"] for x in whack["clicks"]]
        assert any(abs(t - 0.1) < 1e-3 for t in times) and any(abs(t - 0.6) < 1e-3 for t in times), whack
        assert whack["worst_re_programme_db"] > -40.0, whack
        rel = c[f"release_switch_off_{k}"]["worst_re_programme_db"]
        assert rel <= whack["worst_re_programme_db"] - WHACK_MARGIN_DB, (k, rel, whack)
        for case in ("moderate", "retrigger_in_release", "retrigger_in_attack"):
            w = c[f"{case}_{k}"]["worst_re_programme_db"]
            assert w <= SMOOTH_MAX_DB, (case, k, w, c[f"{case}_{k}"])
