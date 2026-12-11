# Sources (PLAN §3)

Every source consulted, where it came from, and what was taken from it. Local copies are
in `refs/<ID>/` (gitignored, never committed). Hardware facts in SPEC.md must cite an
entry here (ID and page) or a DECISIONS.md entry.

Status values:
- **in refs/**: downloaded and identified (title page / first page checked); file name,
  size and SHA-256 prefix given.
- **read**: read for SPEC.md; what was taken from it is listed (set during P1.2-P1.6).
- **not obtained**: located but the host refuses automated download; the user can fetch
  it by hand into the folder given.
- **not found**: searched for and not found; the substitute is named.

P1.1 state (2026-12-11): downloads approved by the user and done. Identities checked
with PyMuPDF (text layer) or by rendering the first pages.

## 1. Service manual and schematics

| ID | Item | Status | File (refs/) | Size, SHA-256 | Notes |
|---|---|---|---|---|---|
| S2 | **Technical Manual, 2nd ed., Manual No. TM1000D.2, Model 1000, S/N 1301 and above, revisions 3.0, 3.1 and 3.2** (S. Jungleib), OCR text layer | read | S2/p5-service-manual-audiofanzine.pdf | 39,491,815 B, 8a61dcdfae3351f3 | **Primary rev 3 source.** From https://medias.audiofanzine.com/files/sequentialcircuitsprophet-5servicemanual-text-470674.pdf ; same file size as archive.org's `_text.pdf` of S1. 134 pages Read: SPEC §2–§6: theory 2-1…2-21, service 4-1…4-16, programming 9-4/9-5, rev 3.1/3.2 sections 8, 10, 12, sheets SD430/SD431/SD334/SD354. |
| S1 | Same TM1000D.2 scan without OCR (image only) | read | S1/sci-p5-service-manual-archive-a.pdf | 19,748,761 B, f947fb5ef6d67bca | archive.org item `synthmanual-sequential-circuits-prophet-5-service-manual`. Use for clearer images of schematics Read: schematic sheets rendered for SPEC (SD431 p50, SD430 p48, SD334 p47, SD354 p108). |
| S1b | Prophet-5 Technical Manual, Manual No. TM1000C, issued January 1980 (6 sections) | in refs/ | S1b/sci-p5-service-manual-archive-b.pdf | 21,648,968 B, 1dca268c965de098 | archive.org item `Sequential_Circuits_Prophet_5_Service_Manual`. **Pre-rev 3**: comparison only, never a source for rev 3 facts |

## 2. Owner's manuals

| ID | Item | Status | File (refs/) | Size, SHA-256 | Notes |
|---|---|---|---|---|---|
| S3 | Prophet-5 Synthesizer Operation Manual, Manual No. CM1000D, Model 1000, **Revision 3.3, S/N 4064 up** (S. Jungleib) | read | S3/sci-p5-owners-manual-archive.pdf | 3,949,000 B, 7ac6d004a22d102e | archive.org item `synthmanual-sequential-circuits-prophet-5-owners-manual`. Image only, 94 pages. Control ranges and functions Read: SPEC: control ranges and behaviour, pages 1-3…3-2. |
| S4 | Prophet-5/-10 (rev 4) User's Guide, version 1.0, October 2020 (Sequential LLC) | in refs/ | S4/p5-rev4-manual-vintageking.pdf | 1,456,634 B, f008ca74e68f1b7a | https://vintageking.com/cdn/shop/files/sequential-prophet-5-manual.pdf . PDF metadata title says "Pro 3 User's Guide" (template leftover); content is the 2020 polyphonic analog synth guide. **Comparison only**: rev 4 facts are not rev 3 facts |

## 3. Chip datasheets

| ID | Item | Status | File (refs/) | Size, SHA-256 | Notes |
|---|---|---|---|---|---|
| S5 | Curtis Electromusic CEM3340/3345 Voltage Controlled Oscillator (original datasheet scan) | read | S5/CEM33403345-VCO-electricdruid.pdf | 3,767,575 B, 9d23f54fe97114c4 | https://electricdruid.net/wp-content/uploads/2020/02/CEM33403345-VCO.pdf . Image only, 6 pages Read: SPEC §3: electrical characteristics p2, frequency equation and reference current p3–p4. |
| S6 | CEM3320 VCF (original datasheet) | not found | — | — | Substitute: S10 (V3320); S9 (AS3320) if obtained |
| S7 | CEM3310 envelope generator (original datasheet) | not found | — | — | Substitute: S11 (AS3310) if obtained |
| S8 | VCA chip on the rev 3 voice board: RCA CA3280 dual OTA (identified from S2 2-9 and SD431) | not found | — | — | No CA3280 datasheet obtained; the 3280 behaviour used in SPEC §5.2 comes from S2 2-9 |
| S9 | Alfa AS3320 VCF datasheet | not obtained | (S9/) | — | https://www.ericasynths.lv/media/AS3320_1eoKoQV.pdf (also linked from https://www.ericasynths.lv/shop/ics/voltage-controlled-filter-as3320): HTTP 404 to automated requests |
| S10 | CoolAudio V3320 voltage controlled filter datasheet | read | S10/V3320-akizuki.pdf | 945,167 B, e33745705cd9c34a | https://akizukidenshi.com/goodsaffix/v3320.pdf . 9 pages, text layer Read: SPEC §4: pole-frequency equation, 18 mV/oct scale, resonance control p6. |
| S11 | Alfa AS3310 envelope generator datasheet | not obtained | (S11/) | — | https://www.ericasynths.lv/media/AS3310.pdf : HTTP 404 to automated requests |
| S12 | Alfa AS3340 VCO datasheet | not obtained | (S12/) | — | https://www.ericasynths.lv/media/AS3340.pdf and as3340.pdf : HTTP 404 to automated requests. S5 (original CEM3340) covers this chip |

## 4. DSP literature

| ID | Item | Status | File (refs/) | Size, SHA-256 | Notes |
|---|---|---|---|---|---|
| L1 | V. Zavalishin, *The Art of VA Filter Design*, rev. 2.1.2 (February 14, 2020) | in refs/ | L1/VAFilterDesign_2.1.2.pdf | 5,092,197 B, a9e82cd6280284ff | Mirror https://www.discodsp.net/VAFilterDesign_2.1.2.pdf (linked from the author's KVR thread); the book's licence allows copying it in full. NI's 2.1.0 URL now returns 404 |
| L2 | A. Huovilainen, "Non-linear digital implementation of the Moog ladder filter", DAFx-04, Naples | in refs/ | L2/huovilainen-dafx04-P_061.pdf | 796,082 B, d8bee4101c859f3e | https://dafx.de/paper-archive/2004/P_061.PDF |
| L3 | S. D'Angelo, V. Välimäki, "An improved virtual analog model of the Moog ladder filter", ICASSP 2013, pp. 729-733 | not found | — | — | Full text paywalled (IEEE). Substitutes: L2, L1 |
| L4 | E. Brandt, "Hard sync without aliasing", ICMC 2001 | in refs/ | L4/brandt-icmc01-hardsync.pdf | 113,499 B, 3b93062b8c274712 | http://www.cs.cmu.edu/~eli/papers/icmc01-hardsync.pdf (verified: title and author on page 1) |
| L5 | V. Välimäki, A. Huovilainen, "Antialiasing oscillators in subtractive synthesis", IEEE Signal Processing Magazine 24(2), 2007, pp. 116-125 (introduces polyBLEP) | not found | — | — | Full text paywalled (IEEE). Substitutes: L6, L7, L8 describe polyBLEP-family methods |
| L6 | F. Esqueda, V. Välimäki, S. Bilbao, "Rounding corners with BLAMP", DAFx-16, Brno (polyBLAMP) | in refs/ | L6/esqueda-dafx16-paper33-rounding-corners-blamp.pdf | 547,691 B, 7ece0726a09efa5d | https://dafx.de/paper-archive/2016/dafxpapers/18-DAFx-16_paper_33-PN.pdf (core.ac.uk copy refused with HTTP 403) |
| L7 | F. Esqueda, S. Bilbao, V. Välimäki, "Aliasing reduction in clipped signals", IEEE Trans. Signal Processing 64(20), 2016, pp. 5255-5267 | in refs/ | L7/pure-ed-07499828.pdf | 1,247,925 B, 04b245b99b3c6c19 | Edinburgh Research Explorer copy, https://www.pure.ed.ac.uk/ws/files/26997332/07499828.pdf |
| L8 | J. Nam, V. Välimäki, J. S. Abel, J. O. Smith, "Efficient antialiasing oscillator algorithms using low-order fractional delay filters", IEEE TASLP 18(4), 2010 | in refs/ | L8/jnam-taslp2010.pdf | 717,232 B, 1be0fa89bec73cca | https://mac.kaist.ac.kr/pubs/jnam-taslp2010.pdf |
| L9 | T. Voipio ("mystran"), "Cheap non-linear zero-delay filters", KVR Audio DSP forum thread | in refs/ | L9/kvr-viewtopic-4925988.html | 196,000 B, 028c982fc42c7953 | https://www.kvraudio.com/forum/viewtopic.php?p=4925988 (page snapshot, first page of the thread) |

## 5. Rev 3 internals (CV mux, S&H scanning, knob resolution, autotune, voice assignment)

| ID | Item | Status | Notes |
|---|---|---|---|
| R1 | Theory of operation in S2 (microprocessor, memory, I/O, ADC/DAC, control matrices) | in refs/ (via S2) | Expected main source for P1.6 |
| R2 | Other published descriptions | not found | Searches returned only general histories. Unknown values will be marked UNVERIFIED in SPEC.md and resolved by DECISIONS.md entries |

## For the user (optional)
The three Alfa datasheets (S9, S11, S12) are refused to automated downloads. If you want
them, download them in a browser from the links above into `refs/S9/`, `refs/S11/` and
`refs/S12/`; the spec work does not depend on them (S10 and S5 cover the same chips).
