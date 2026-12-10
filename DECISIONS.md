# DECISIONS

Every design choice with the alternatives and the evidence. Unknown hardware values
(`UNVERIFIED` in spec/SPEC.md) are resolved here with a rationale. Threshold changes
and golden-file regenerations need an entry here first.

## Index
<!-- One line per entry: - D-001 Title (task ID) -->
- D-001 Fuzz failure limits: peak and DC runaway (P2.6)

---

<!-- Entry format:
## D-### Title (task ID, YYYY-MM-DD)
Options considered: ...
Evidence: measured numbers / plots in reports/...
Choice and reason: ...
-->

## D-001 Fuzz failure limits: peak and DC runaway (P2.6, 2026-12-10)
Options considered: (a) peak limit at 1.0 (full scale); (b) 2.0 (+6 dBFS); (c) no peak
limit, NaN/Inf only. DC: (a) mean over whole render; (b) mean over a trailing window.
Evidence: the skeleton renders silence, so no measured engine output exists yet. PLAN §5
P2 asks for "bounded peak" and "no DC runaway" without numbers.
Choice and reason: peak <= 2.0 linear: resonant filter and mixer drive can legitimately
exceed full scale before the output stage is calibrated (P7.3); 2.0 still catches
runaway. DC: |mean| <= 0.1 over the trailing 0.1 s, so a slow ramp or stuck offset at the
end of a render fails while transients early on do not. Revisit both at P7.3 (output
level calibration) with measured preset peaks; tightening needs no entry, loosening does.
