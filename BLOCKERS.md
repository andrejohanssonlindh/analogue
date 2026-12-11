# BLOCKERS

Tasks that failed after the retry budget (3 substantially different approaches),
marked `[!]` in TASKS.md. Each entry has enough detail to resume without re-running.

<!-- Entry format:
## <task ID> Title (YYYY-MM-DD)
Approaches tried:
1. ... -> result (measured numbers / error output)
2. ...
3. ...
Diagnosis: what is known about why it fails.
Needed to unblock: information, tool, or human decision.
-->

## P1.1 Obtain sources (2026-12-10) — RESOLVED 2026-12-11 (user approved downloads; see spec/sources.md)
Blocked on: user approval to download. Downloading files needs explicit permission
from the user, asked in chat on 2026-12-10, no answer yet.
Done so far: candidate sources located by web search and logged with links and status in
spec/sources.md (commit 0148aea). refs/ is empty. Not found online: the original CEM3320/
CEM3310 datasheets, and full text of Välimäki & Huovilainen 2007 and D'Angelo &
Välimäki 2013 (IEEE paywall); substitutes are named in spec/sources.md.
Unblock: user says yes (then download the "located" items into refs/ and log them), or the
user puts the files into refs/ themselves. Then set P1.1 back to [ ].

## P5.8 Real ngspice run (2026-12-11) — RESOLVED: user said yes to installing ngspice; now task P5.8a
P5.8 is done through its comparison-report branch (D-027: continuous-time cross-check).
A SPICE run of a behavioural OTA cascade would also need ngspice installed, which needs
the user's approval (asked in chat 2026-12-11, no answer yet). D-027 explains why a
behavioural netlist would mostly re-encode the same equations.
Needed to unblock: user says yes to installing ngspice, or no (close this entry).

