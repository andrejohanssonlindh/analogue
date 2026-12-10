# Sources (PLAN §3)

Every source consulted, where it came from, and what was taken from it. Local copies go
in `refs/` (gitignored, never committed). Hardware facts in SPEC.md must cite an entry
here or a DECISIONS.md entry.

Status values:
- **located**: a candidate copy has been found online but not yet downloaded or read.
- **in refs/**: downloaded; the file name is given.
- **read**: read, and what was taken from it is listed.
- **not found**: searched for and not found; the substitute is named.

P1.1 state (2026-12-10): candidates located by web search; downloads wait for the
user's approval (refs/ is empty). Nothing below has been read yet, so no hardware facts
are recorded.

## 1. Service manual and schematics (rev 3)

| # | Item | Status | Where | Notes |
|---|---|---|---|---|
| S1 | Prophet-5 technical manual TM1000D (2nd ed., TM1000D.2), revisions 3.0/3.1/3.2, serial 1301 and up. Section 3: schematics and pictorials; Section 10: rev 3.1/3.2 schematics; Section 11: 3.0/3.1 to 3.2 conversion | located | archive.org collection `synthmanuals-sequential` (listed on https://sdiy.info/wiki/Sequential_Circuits_Prophet-5); also https://emusic-diy.org/sequentialmanuals:prophet5 | Primary source for voice board, control board, power supply. Per search snippets its theory section covers the microprocessor, memory, I/O, control matrices, and the rev 3 ADC/DAC and CV system (to confirm when read) |
| S2 | Prophet-5 service manual scan (revision unconfirmed) | located | https://medias.audiofanzine.com/files/sequentialcircuitsprophet-5servicemanual-text-470674.pdf | Check which revision it covers before using |

## 2. Owner's manuals

| # | Item | Status | Where | Notes |
|---|---|---|---|---|
| S3 | Prophet-5 owner's manual, rev 3.3 era | located | archive.org collection `synthmanuals-sequential` (via sdiy.info) | Control ranges, panel functions |
| S4 | Prophet-5 rev 4 manual (comparison) | located | https://vintageking.com/cdn/shop/files/sequential-prophet-5-manual.pdf (title says Prophet-5; revision to confirm) | Comparison only; rev 4 facts must not be used as rev 3 facts |

## 3. Chip datasheets

| # | Item | Status | Where | Notes |
|---|---|---|---|---|
| S5 | CEM3340 / CEM3345 VCO (original) | located | linked from https://sdiy.info/wiki/CEM3340 (hosted on electricdruid.net) | |
| S6 | CEM3320 VCF (original) | not found yet | — | Substitutes: S9 (AS3320), S10 (V3320) |
| S7 | CEM3310 envelope generator (original) | not found yet | — | Substitute: S11 (AS3310) |
| S8 | VCA chip on the rev 3 voice board | not identified | — | Identify from S1 schematic first |
| S9 | Alfa AS3320 VCF datasheet (v.8, 2020) | located | https://www.ericasynths.lv/media/AS3320_1eoKoQV.pdf | Manufacturer's datasheet |
| S10 | CoolAudio V3320 VCF datasheet | located | https://akizukidenshi.com/goodsaffix/v3320.pdf ; copy at https://cdn.mediavalet.com/aunsw/musictribe/aotd0U6TrU6r4noUa8bcXw/Jx-H04sfxE6J88UnhFu7rA/Original/Cool%20Audio_Data_Sheet_V3320_VCF.pdf | Distributor/third-party hosts; compare the two copies |
| S11 | Alfa AS3310 envelope generator datasheet | located | https://www.ericasynths.lv/media/AS3310.pdf | |
| S12 | Alfa AS3340 / AS3340A VCO datasheet (v.7, 2020; v.3, 2017) | located | https://www.ericasynths.lv/media/AS3340.pdf ; https://www.ericasynths.lv/media/as3340.pdf | |

## 4. DSP literature

| # | Item | Status | Where | Notes |
|---|---|---|---|---|
| L1 | V. Zavalishin, *The Art of VA Filter Design*, rev. 2.1.0 (2018) / 2.1.2 | located | https://www.native-instruments.com/fileadmin/ni_media/downloads/pdf/VAFilterDesign_2.1.0.pdf | Author permits copying the complete book |
| L2 | A. Huovilainen, "Non-linear digital implementation of the Moog ladder filter", DAFx-04 | located | https://dafx.de/paper-archive/2004/P_061.PDF | Official DAFx archive |
| L3 | S. D'Angelo, V. Välimäki, "An improved virtual analog model of the Moog ladder filter", ICASSP 2013, pp. 729-733 | not found (full text) | IEEE Xplore (paywalled) | Metadata confirmed. Substitutes: L2, L1 |
| L4 | E. Brandt, "Hard sync without aliasing", ICMC 2001 | located (unverified) | http://www.cs.cmu.edu/~eli/papers/icmc01-hardsync.pdf (cited in a code comment; not yet checked) | |
| L5 | V. Välimäki, A. Huovilainen, "Antialiasing oscillators in subtractive synthesis", IEEE Signal Processing Magazine 24(2), 2007, pp. 116-125 (introduces polyBLEP) | not found (full text) | IEEE (paywalled) | Substitute: L6, L7 describe polyBLEP |
| L6 | F. Esqueda, V. Välimäki, polyBLAMP (DAFx-16) | located | https://core.ac.uk/download/77046163.pdf | |
| L7 | F. Esqueda, S. Bilbao, V. Välimäki, antialiasing follow-up describing polyBLEP/polyBLAMP | located | https://core.ac.uk/download/77046162.pdf | |
| L8 | J. Nam, V. Välimäki, J. Abel, J. Smith, antialiasing oscillators with fractional-delay filters, IEEE TASLP 18(4), 2010 | located | https://mac.kaist.ac.kr/pubs/jnam-taslp2010.pdf | Background |
| L9 | T. Voipio ("mystran"), "Cheap non-linear zero-delay filters", KVR Audio DSP forum thread | located | https://www.kvraudio.com/forum/viewtopic.php?p=4925988 | Save as a page snapshot |

## 5. Rev 3 internals (CV mux, S&H scanning, knob resolution, autotune, voice assignment)

| # | Item | Status | Where | Notes |
|---|---|---|---|---|
| R1 | Theory of operation in S1 (microprocessor, ADC/DAC, control matrices) | located (via S1) | see S1 | Expected main source for this section |
| R2 | Other published descriptions | not found yet | — | Searches returned only general histories; none gave figures. Unknown values will be marked UNVERIFIED in SPEC.md |
