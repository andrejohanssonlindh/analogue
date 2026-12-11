# Filter oversampling: 2x vs 4x (P5.9, D-028)

| Measure | Limit | 2x | 4x |
|---|---|---|---|
| filter.linear.max_dev_db | 0.5 | 1.842 ✗ | 0.373 ✓ |
| filter.selfosc.pitch_error_cents | 5.0 | 4.564 ✓ | 0.179 ✓ |
| filter.fm.alias_db | -60.0 | -57.08 ✗ | -60.46 ✓ |
| filter.solver.error_energy_db | -60.0 | -68.45 ✓ | -66.16 ✓ |
| ct_error_energy_db (no threshold) | — | -36.53 | -48.47 |

Chosen: **4x** (all thresholds met: True; 2x: False).

CPU (machine-dependent; reports/filter-oversampling-speed.json, not committed): NR filter ns per 48 kHz output sample per voice = ns per internal sample × factor.
