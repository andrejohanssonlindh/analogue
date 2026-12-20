//! Curdle's engine: up to 4 voices, each a swarm (`swarm::Swarm`), an envelope and a
//! stereo state-variable filter; the bonds between voices; the tide; the stereo output
//! (docs/instruments/curdle/PLAN.md §2, D-204).
//!
//! Control rate: every `CTRL` samples each voice's drive (pitch, coupling, noise, pulse
//! width, filter cutoff) and the bond pairs are recomputed. Per sample: every sounding
//! voice's mean fields, then the bond fields from the other voices' mean fields, then
//! every voice's step (a synchronous update), its DC offset, level, envelope and filter.

use crate::indicators;
use crate::map;
use crate::params::{self, Live, Patch, SetResult};
use crate::swarm::{self, Drive, MAX_H, N, Swarm};
use dsp::env::{Adsr, Stage};
use dsp::rng::Rng;
use dsp::svf2::Svf2;
use kit::alloc::{Action, Allocator};

/// Most voices (the `voices` setting, 1..=4).
pub const MAX_VOICES: usize = 4;
/// Frames per control-rate update.
pub const CTRL: usize = 32;
/// Frames the tests render per call (any length works).
pub const BLOCK_FRAMES: usize = 128;
/// The coupling floor added to the spread's critical coupling, Hz.
pub const FLOOR_HZ: f32 = 1.5;
/// Critical coupling over the spread's standard deviation, Gaussian: 2√(2π)/π.
pub const KC_PER_SIGMA: f32 = 1.595_769;
/// Bond strength at BOND 1, as a fraction of the voice's frequency.
pub const BOND_FRACTION: f32 = 0.04;
/// Widest bond: the pitch ratio's distance from p/q, cents.
pub const BOND_CENTS: f32 = 25.0;
/// Widest pulse, turns (GRAIN 0), and the narrowest in samples (GRAIN 1).
pub const PULSE_MAX_TURNS: f32 = 0.16;
pub const PULSE_MIN_SAMPLES: f32 = 1.3;
/// Most gain a pulse gets (its RMS made 0.5): far down the range a pulse is a click.
pub const PULSE_GAIN_MAX: f32 = 24.0;
/// The MOD wheel's coupling at full, × edge.
pub const WHEEL_COUPLE: f32 = 3.0;
/// The voice level at a cloud's 1/√N (raised so a voice sits near other instruments).
pub const LEVEL: f32 = 1.0;
/// Pitch bend range, semitones.
pub const BEND_ST: f32 = 2.0;

#[derive(Clone, Debug)]
struct Voice {
    swarm: Swarm,
    env: Adsr,
    svf: [Svf2; 2],
    rng: Rng,
    key: u8,
    velocity: f32,
    /// Seconds since the note started (SET's ramp).
    t_on: f32,
    drive: Drive,
    /// Pulse DC per oscillator (the von Mises mean) and the pulse gain.
    pulse_mean: f32,
    pulse_gain: f32,
    kappa: f32,
    /// Smoothed order for the level compensation.
    r_smooth: f32,
    /// Level gain this control period.
    gain: f32,
    cutoff_hz: f32,
    hz: f32,
    /// Bond strength from this voice's side, turns per sample.
    bond_k: f32,
    active: bool,
}

impl Voice {
    fn new(fs: f32, rng: &mut Rng) -> Self {
        let swarm = Swarm::new(rng);
        Self {
            swarm,
            env: Adsr::new(fs),
            svf: [Svf2::new(fs); 2],
            rng: Rng::new(u64::from(rng.next_u32()) << 32 | u64::from(rng.next_u32())),
            key: 60,
            velocity: 1.0,
            t_on: 0.0,
            drive: Drive::default(),
            pulse_mean: 0.0,
            pulse_gain: 0.0,
            kappa: -1.0,
            r_smooth: 0.0,
            gain: 0.0,
            cutoff_hz: 1000.0,
            hz: 261.63,
            bond_k: 0.0,
            active: false,
        }
    }
}

/// One bond: voice `a`'s harmonic `p` locks to voice `b`'s harmonic `q` (f_b / f_a ≈ p / q).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bond {
    pub a: usize,
    pub b: usize,
    pub p: usize,
    pub q: usize,
}

/// The nearest p/q (p, q ≤ `MAX_H`, lowest terms) to the ratio `r` = f_b / f_a, if it is
/// within `BOND_CENTS`; ties go to the smaller p + q.
pub fn bond_ratio(r: f32) -> Option<(usize, usize)> {
    if !(r.is_finite() && r > 0.0) {
        return None;
    }
    let mut best: Option<(usize, usize, f32)> = None;
    for q in 1..=MAX_H {
        for p in 1..=MAX_H {
            if gcd(p, q) != 1 {
                continue;
            }
            let c = (1200.0 * libm::log2f(r * q as f32 / p as f32)).abs();
            if c <= BOND_CENTS
                && best
                    .is_none_or(|(bp, bq, bc)| c < bc - 1e-3 || (c <= bc + 1e-3 && p + q < bp + bq))
            {
                best = Some((p, q, c));
            }
        }
    }
    best.map(|(p, q, _)| (p, q))
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

pub struct Engine {
    fs: f32,
    patch: Patch,
    live: Live,
    voices: [Voice; MAX_VOICES],
    alloc: Allocator,
    n_voices: usize,
    ctrl_left: usize,
    /// Frames of the current control period cut short by note-ons (not elapsed).
    ctrl_skip: usize,
    tide_phase: f32,
    bonds: [Bond; 6],
    n_bonds: usize,
    env_dirty: bool,
    dc: [f32; 2],
    dc_out: [f32; 2],
    dc_a: f32,
}

impl Engine {
    pub fn new(fs: f32, seed: u64) -> Self {
        let voices = core::array::from_fn(|v| {
            let mut r = Rng::stream(seed, v as u64 + 1);
            Voice::new(fs, &mut r)
        });
        let mut e = Self {
            fs,
            patch: Patch::default(),
            live: Live::default(),
            voices,
            alloc: Allocator::new(MAX_VOICES),
            n_voices: MAX_VOICES,
            ctrl_left: 0,
            ctrl_skip: 0,
            tide_phase: 0.0,
            bonds: [Bond::default(); 6],
            n_bonds: 0,
            env_dirty: true,
            dc: [0.0; 2],
            dc_out: [0.0; 2],
            dc_a: 1.0 - libm::expf(-core::f32::consts::TAU * 8.0 / fs),
        };
        e.update_env();
        e
    }

    /// The tide's phase, in turns (tests).
    pub fn tide_phase(&self) -> f32 {
        self.tide_phase
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    /// Set a control by id (panel units).
    pub fn set(&mut self, id: &str, v: f32) -> SetResult {
        let r = params::set(&mut self.patch, &mut self.live, id, v);
        if r == SetResult::Patch {
            self.env_dirty = true;
        }
        r
    }

    pub fn set_patch(&mut self, p: &Patch) {
        self.patch = *p;
        self.env_dirty = true;
    }

    pub fn voices(&self) -> usize {
        self.n_voices
    }

    pub fn set_voices(&mut self, n: usize) {
        let n = n.clamp(1, MAX_VOICES);
        if n != self.n_voices {
            self.n_voices = n;
            self.alloc = Allocator::new(n);
            // The new allocator knows no held keys: release every voice (as Fivefold does),
            // or the held ones would never see their note-off.
            for v in &mut self.voices {
                v.env.gate(false);
            }
        }
    }

    /// The bonds in effect (tests, the page).
    pub fn bonds(&self) -> &[Bond] {
        &self.bonds[..self.n_bonds]
    }

    /// Voice `v`'s order at harmonic `h`, its mean frequency (Hz) and whether it sounds.
    pub fn voice_state(&self, v: usize, h: usize) -> (f32, f32, bool) {
        let x = &self.voices[v.min(MAX_VOICES - 1)];
        (x.swarm.order(h), x.swarm.mean_freq() * self.fs, x.active)
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(key);
        }
        if let Action::Assign { voice, key, .. } = self.alloc.note_on(key) {
            self.start_voice(voice, key, velocity);
        }
    }

    pub fn note_off(&mut self, key: u8) {
        if let Action::Release { voice } = self.alloc.note_off(key) {
            self.voices[voice].env.gate(false);
        }
    }

    fn start_voice(&mut self, v: usize, key: u8, velocity: u8) {
        let start = map::FRACTION.at(self.patch.start);
        let spread = map::SPREAD_CENTS.at(self.patch.spread);
        let hz = self.pitch_hz(key);
        let inc = (hz / self.fs).min(swarm::MAX_INC);
        let x = &mut self.voices[v];
        x.key = key;
        x.velocity = 0.35 + 0.65 * f32::from(velocity.min(127)) / 127.0;
        x.t_on = 0.0;
        x.swarm.set_spread(spread);
        if !x.active || x.env.level() < 1e-3 {
            x.swarm.strike(&mut x.rng, start, inc);
            x.svf.iter_mut().for_each(Svf2::reset);
            x.r_smooth = x.swarm.order(1);
        } else {
            x.swarm.retune(inc);
        }
        x.active = true;
        x.env.gate(false);
        x.env.gate(true);
        // The new note's drive at once (not at the next control period); the frames the
        // period still had are not counted as time passed (CU1.9).
        self.ctrl_skip += self.ctrl_left;
        self.ctrl_left = 0;
    }

    fn pitch_hz(&self, key: u8) -> f32 {
        let bend = BEND_ST * self.live.pitch_wheel.clamp(-1.0, 1.0);
        let oct = (f32::from(key) - 69.0 + bend) / 12.0 + map::range_oct(self.patch.range);
        440.0 * libm::exp2f(oct)
    }

    fn update_env(&mut self) {
        let p = &self.patch;
        let (a, d, s, r) = (
            map::ATTACK_S.at(p.attack),
            map::TIME_S.at(p.decay),
            map::FRACTION.at(p.sustain),
            map::TIME_S.at(p.release),
        );
        for v in &mut self.voices {
            v.env.set_times(a, d, s, r);
        }
        self.env_dirty = false;
    }

    /// Control-rate update of every voice's drive and the bonds.
    fn control(&mut self) {
        if self.env_dirty {
            self.update_env();
        }
        let fs = self.fs;
        let dt = CTRL.saturating_sub(self.ctrl_skip) as f32 / fs;
        self.ctrl_skip = 0;
        let p = self.patch;
        let spread = map::SPREAD_CENTS.at(p.spread);
        let m = map::clusters(p.clusters);
        let alpha = map::TWIST_DEG.at(p.twist).to_radians();
        let twist = (libm::cosf(alpha), -libm::sinf(alpha));
        let heat = map::HEAT.at(p.heat);
        let tau = map::INERTIA_S.at(p.inertia);
        let beta = if tau <= 0.0 {
            1.0
        } else {
            1.0 - libm::expf(-1.0 / (tau * fs))
        };
        let set_s = map::SET_S.at(p.set);
        let grain = map::FRACTION.at(p.grain);
        let width = map::FRACTION.at(p.width);
        // The tide.
        self.tide_phase += map::TIDE_HZ.at(p.tide_rate) * dt;
        self.tide_phase -= libm::floorf(self.tide_phase);
        let tide =
            map::TIDE_DEPTH.at(p.tide_depth) * libm::sinf(core::f32::consts::TAU * self.tide_phase);
        let couple =
            (map::COUPLE.at(p.couple) + WHEEL_COUPLE * self.live.mod_wheel.clamp(0.0, 1.0) + tide)
                .max(0.0);
        let bond = map::FRACTION.at(p.bond);
        let (cutoff, track, env_oct) = (
            map::CUTOFF_HZ.at(p.cutoff),
            map::FRACTION.at(p.track),
            map::ENV_OCT.at(p.env_amt),
        );
        for vi in 0..MAX_VOICES {
            let hz = self.pitch_hz(self.voices[vi].key);
            let x = &mut self.voices[vi];
            if x.active && x.env.stage() == Stage::Idle {
                x.active = false;
            }
            if !x.active {
                continue;
            }
            x.hz = hz;
            let inc = (hz / fs).min(swarm::MAX_INC);
            x.swarm.set_spread(spread);
            x.swarm.set_width(width);
            // The edge for this spread: K_c for the spread's σ, plus the floor.
            let sigma = inc * core::f32::consts::LN_2 / 1200.0 * spread;
            let scale = KC_PER_SIGMA * sigma + FLOOR_HZ / fs;
            x.t_on += dt;
            let ramp = if set_s < 1e-3 {
                1.0
            } else {
                1.0 - libm::expf(-x.t_on / set_s)
            };
            let k = couple * scale * ramp;
            let r = x.swarm.order(1).max(x.swarm.order(m));
            x.r_smooth += (r - x.r_smooth) * (1.0 - libm::expf(-dt / 0.01));
            let noise =
                libm::sqrtf(12.0 * core::f32::consts::PI * heat * scale) / core::f32::consts::TAU;
            // Pulse width: GRAIN between the widest and the narrowest band-limited one.
            let w_min = PULSE_MIN_SAMPLES * inc;
            let w = (PULSE_MAX_TURNS * libm::powf(w_min / PULSE_MAX_TURNS, grain)).max(w_min);
            let kappa = swarm::kappa_for_width(w);
            if (kappa - x.kappa).abs() > 1e-4 * kappa {
                x.kappa = kappa;
                let mu = swarm::vm_mean(f64::from(kappa));
                let var = (swarm::vm_mean(2.0 * f64::from(kappa)) - mu * mu).max(1e-12);
                x.pulse_mean = mu as f32;
                x.pulse_gain = ((0.5 / libm::sqrt(var)) as f32).min(PULSE_GAIN_MAX);
            }
            // TWIST pulls a locked swarm flat by k·R·sin α: the note is raised by as much,
            // so a locked swarm stays in tune at any twist.
            let comp = k * x.r_smooth * libm::sinf(alpha);
            x.drive = Drive {
                inc: (inc + comp).min(swarm::MAX_INC),
                k,
                m,
                twist,
                noise,
                beta,
                kappa2: swarm::kappa2(kappa),
            };
            // Level: 1/√N for a cloud; a curdled voice blooms by a third of the coherent
            // sum's rise in dB (D-204).

            let coh = 1.0 + (N as f32 - 1.0) * x.r_smooth * x.r_smooth;
            x.gain = LEVEL * x.pulse_gain / libm::sqrtf(N as f32) * libm::powf(coh, -1.0 / 3.0);
            let env = x.env.level();
            x.cutoff_hz = (cutoff * libm::powf(hz / 261.63, track) * libm::exp2f(env_oct * env))
                .clamp(20.0, 0.45 * fs);
            x.bond_k = bond * BOND_FRACTION * inc * ramp;
        }
        // Bonds between sounding voices.
        self.n_bonds = 0;
        for v in &mut self.voices {
            v.swarm.bond_to = 0;
            v.swarm.export_to = 0;
        }
        if bond > 0.0 {
            for a in 0..MAX_VOICES {
                for b in a + 1..MAX_VOICES {
                    let (va, vb) = (&self.voices[a], &self.voices[b]);
                    if !(va.active && vb.active) || self.n_bonds == self.bonds.len() {
                        continue;
                    }
                    if let Some((p, q)) = bond_ratio(vb.hz / va.hz) {
                        self.bonds[self.n_bonds] = Bond { a, b, p, q };
                        self.n_bonds += 1;
                        let sa = &mut self.voices[a].swarm;
                        sa.bond_to = sa.bond_to.max(p);
                        sa.export_to = sa.export_to.max(p);
                        let sb = &mut self.voices[b].swarm;
                        sb.bond_to = sb.bond_to.max(q);
                        sb.export_to = sb.export_to.max(q);
                    }
                }
            }
        }
    }

    /// Render stereo frames. `r` empty: the mono mix into `l`.
    fn render(&mut self, l: &mut [f32], r: &mut [f32]) {
        let stereo = r.len() == l.len();
        let volume = map::VOLUME.at(self.patch.volume);
        let reso = map::Q.at(self.patch.reso);
        let morph = map::FRACTION.at(self.patch.filter_mode);
        for i in 0..l.len() {
            if self.ctrl_left == 0 {
                self.control();
                self.ctrl_left = CTRL;
            }
            self.ctrl_left -= 1;
            // Fields of every sounding voice, then the bond fields, then the steps.
            for x in &mut self.voices {
                if x.active {
                    let to = x.drive.m.max(x.swarm.bond_to).max(x.swarm.export_to);
                    x.swarm.fields(to);
                    x.swarm.bond = [(0.0, 0.0); MAX_H + 1];
                }
            }
            for n in 0..self.n_bonds {
                let Bond { a, b, p, q } = self.bonds[n];
                let (za, zb) = (self.voices[a].swarm.z[p], self.voices[b].swarm.z[q]);
                let (ka, kb) = (self.voices[a].bond_k, self.voices[b].bond_k);
                let ba = &mut self.voices[a].swarm.bond[p];
                ba.0 += ka * zb.0;
                ba.1 += ka * zb.1;
                let bb = &mut self.voices[b].swarm.bond[q];
                bb.0 += kb * za.0;
                bb.1 += kb * za.1;
            }
            let (mut sl, mut sr) = (0.0f32, 0.0f32);
            for x in &mut self.voices {
                if !x.active {
                    continue;
                }
                let (pl, pr) = x.swarm.step(&x.drive);
                let (ml, mr) = x.swarm.pan_sums();
                let g = x.gain * x.velocity * x.env.process();
                let vl = (pl - x.pulse_mean * ml) * g;
                let vr = (pr - x.pulse_mean * mr) * g;
                let fl = x.svf[0].process(vl, x.cutoff_hz, reso).morph(morph);
                let fr = x.svf[1].process(vr, x.cutoff_hz, reso).morph(morph);
                sl += fl;
                sr += fr;
            }
            let mut out = [sl * volume, sr * volume];
            for c in 0..2 {
                self.dc[c] += self.dc_a * (out[c] - self.dc[c]);
                out[c] = dsp::softsat::soft_limit(out[c] - self.dc[c], 0.8, 1.0);
                self.dc_out[c] = out[c];
            }
            if stereo {
                l[i] = out[0];
                r[i] = out[1];
            } else {
                l[i] = 0.5 * (out[0] + out[1]);
            }
        }
    }

    pub fn settle(&mut self, seconds: f64) {
        let mut buf = [0.0f32; BLOCK_FRAMES];
        let mut left = (seconds * f64::from(self.fs)) as usize;
        while left > 0 {
            let n = left.min(BLOCK_FRAMES);
            self.render(&mut buf[..n], &mut []);
            left -= n;
        }
    }

    pub fn process(&mut self, out: &mut [f32]) {
        self.render(out, &mut []);
    }

    pub fn process_stereo(&mut self, l: &mut [f32], r: &mut [f32]) {
        let n = l.len().min(r.len());
        self.render(&mut l[..n], &mut r[..n]);
    }

    /// Indicator `k` (crate::indicators order).
    pub fn indicator(&self, k: usize) -> f32 {
        use indicators::{LEVEL, ORDER, PHASE};
        if k < LEVEL {
            let x = &self.voices[k - ORDER];
            return if x.active {
                x.r_smooth.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
        if k < PHASE {
            let x = &self.voices[k - LEVEL];
            return if x.active {
                x.env.level().clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
        let i = k - PHASE;
        if i >= MAX_VOICES * N {
            return f32::NAN;
        }
        let x = &self.voices[i / N];
        let reference = x.swarm.mean_phase(x.drive.m);
        x.swarm.rel_phase(i % N, reference)
    }
}

impl kit::Instrument for Engine {
    const ID: &'static str = "curdle";
    const PATCH: &'static [kit::params::ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    /// Voices 1..4 (default 4).
    const SETTINGS: &'static [&'static str] = &["voices"];
    const INDICATORS: &'static [&'static str] = &indicators::NAMES;
    const AUDIO_OUT: usize = 2;
    const DEFAULT_SEED: u64 = 0x00C0_DD1E;

    fn new(sample_rate: f32, seed: u64) -> Option<Self> {
        (8_000.0..=384_000.0)
            .contains(&sample_rate)
            .then(|| Engine::new(sample_rate, seed))
    }

    fn param_count() -> usize {
        params::PATCH_CONTROLS.len() + params::LIVE_CONTROLS.len() + params::ACTION_IDS.len()
    }

    fn param_id(i: usize) -> Option<&'static str> {
        let (np, nl) = (params::PATCH_CONTROLS.len(), params::LIVE_CONTROLS.len());
        if i < np {
            Some(params::PATCH_CONTROLS[i].id)
        } else if i < np + nl {
            Some(params::LIVE_CONTROLS[i - np].id)
        } else {
            params::ACTION_IDS.get(i - np - nl).copied()
        }
    }

    fn is_action(i: usize) -> bool {
        let n = params::PATCH_CONTROLS.len() + params::LIVE_CONTROLS.len();
        (n..n + params::ACTION_IDS.len()).contains(&i)
    }

    fn settle(&mut self, seconds: f64) {
        Engine::settle(self, seconds);
    }

    fn set(&mut self, i: usize, value: f32) -> bool {
        <Self as kit::Instrument>::param_id(i)
            .is_some_and(|id| Engine::set(self, id, value) != SetResult::Unknown)
    }

    fn get(&self, i: usize) -> f32 {
        <Self as kit::Instrument>::param_id(i)
            .and_then(|id| params::get(&self.patch, &self.live, id))
            .unwrap_or(f32::NAN)
    }

    fn load_patch(&mut self, values: &[f32]) {
        let mut patch = self.patch;
        let mut live = self.live;
        for (c, &v) in params::PATCH_CONTROLS.iter().zip(values) {
            params::set(&mut patch, &mut live, c.id, params::quantise(c, v));
        }
        self.set_patch(&patch);
    }

    fn note_on(&mut self, note: u8, velocity: u8) {
        Engine::note_on(self, note, velocity);
    }

    fn note_off(&mut self, note: u8) {
        Engine::note_off(self, note);
    }

    fn indicator(&self, k: usize) -> f32 {
        Engine::indicator(self, k)
    }

    fn set_settings(&mut self, values: &[f32]) {
        if let Some(v) = values.first().copied().filter(|v| v.is_finite()) {
            self.set_voices(libm::roundf(v.clamp(1.0, MAX_VOICES as f32)) as usize);
        }
    }

    fn setting(&self, k: usize) -> f32 {
        match k {
            0 => self.n_voices as f32,
            _ => f32::NAN,
        }
    }

    fn setting_range(k: usize) -> Option<(f32, f32)> {
        (k == 0).then_some((1.0, MAX_VOICES as f32))
    }

    fn setting_step(k: usize) -> Option<f32> {
        (k == 0).then_some(1.0)
    }

    fn process(&mut self, out: &mut [f32]) {
        Engine::process(self, out);
    }

    fn process_audio(&mut self, _inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let [l, r] = out;
        if r.len() == l.len() {
            self.process_stereo(l, r);
        } else {
            self.process(l);
        }
    }
}
