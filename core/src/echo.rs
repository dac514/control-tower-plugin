//! The echo (module 910828). It is mono. The loop is a high-pass at 150 Hz, a soft clip, a
//! low-pass at 4.8 kHz and a delay of 40 to 420 ms, which two slow LFOs wobble like tape. Erase
//! mutes the loop. Above a Repeat of 0.9 the feedback goes past 1, and the echo feeds itself.
//!
//! While something holds the echo (Send, Siren, Drum, Crash or Loop), the feedback follows Repeat.
//! When nothing holds it, the feedback fades after 8 seconds, so the echo rings out.
//!
//! The tape deck row is not in the web app. Drive is a gain on the input, so the sound hits the
//! soft clip harder and comes back louder and dirtier. Lo Cut and Hi Cut move the two filters of
//! the loop. Each repeat passes them again, so with a high Lo Cut every repeat is thinner than the
//! one before. The time can reach 4 seconds. Loop stops the recording and sends
//! a play head round the last stretch of the delay line, like a tape loop. Reverse plays the echo
//! backwards: each stretch of one echo time comes back turned round, one stretch later, and a
//! tape loop runs the other way. With Drive at 0, the filters at 150 Hz and 4.8 kHz, and Loop and
//! Reverse off, the echo is that of the web app.

use crate::state::{MAX_ECHO_SECONDS, echo_seconds, feedback};
use crate::webaudio::{Biquad, Curve, Delay, Kind, Lfo, Param};

/// The filter frequencies move once per render quantum, as a k-rate `AudioParam` does.
const QUANTUM: u32 = 128;
/// Drive at 1 is this gain on the input, in dB.
const DRIVE_DB: f64 = 18.0;
/// The crossfade at the seam of a tape loop, and when Loop turns off.
const SEAM_SECONDS: f64 = 0.005;
/// A tape loop ends this long before the newest sample. The wobble of the play head needs the
/// room, so that the loop starts on the very sample the echo was about to play.
const MARGIN_SECONDS: f64 = 0.002;
/// The shortest tape loop.
const MIN_LOOP_SECONDS: f64 = 0.02;
/// How many samples of old tape are wiped per sample, after Loop turns on.
const CLEAN_STEP: usize = 64;

/// The controls the echo reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// The echo time in seconds, up to [`MAX_ECHO_SECONDS`].
    pub seconds: f64,
    pub repeat: f64,
    pub level: f64,
    pub erase: bool,
    pub held: bool,
    /// 0 to 1.
    pub drive: f64,
    /// The high-pass and the low-pass of the loop, in Hz.
    pub lo_cut: f64,
    pub hi_cut: f64,
    pub looping: bool,
    pub reverse: bool,
}

impl Settings {
    /// The echo of the web app, held, at full level.
    pub fn web_app(seconds: f64, repeat: f64) -> Self {
        Settings {
            seconds,
            repeat,
            level: 1.0,
            erase: false,
            held: true,
            drive: 0.0,
            lo_cut: crate::state::LO_CUT_HZ,
            hi_cut: crate::state::HI_CUT_HZ,
            looping: false,
            reverse: false,
        }
    }
}

/// A tape loop: a stretch of the delay line and a play head that goes round it. Positions are in
/// samples.
#[derive(Debug, Clone, Copy)]
struct Tape {
    /// Where the stretch starts in the delay line.
    start: f64,
    len: f64,
    /// The play head, from 0 to `len`.
    phase: f64,
    /// The length of the crossfade at the end of the stretch.
    seam: f64,
    /// The length of the tape between the end of the stretch and the newest sample.
    margin: f64,
}

impl Tape {
    /// The sample under the play head, which `offset` samples of wobble move. Near the end of
    /// the stretch, the sound fades into what came just before the start, so the seam is smooth.
    #[inline]
    fn read(&self, delay: &Delay, offset: f64) -> f64 {
        let q = (self.phase - offset).rem_euclid(self.len);
        let main = delay.at(self.start + q);
        let into = q - (self.len - self.seam);
        if into > 0.0 {
            let before = delay.at(self.start + q - self.len);
            main + (before - main) * (into / self.seam)
        } else {
            main
        }
    }

    /// Move the play head by `rate` samples. With `erase` below 1, the erase head wipes the tape
    /// it passes.
    #[inline]
    fn advance(&mut self, delay: &mut Delay, rate: f64, erase: f64) {
        let next = self.phase + rate;
        if erase < 1.0 {
            let (from, to) = if rate >= 0.0 {
                (self.phase.floor() as i64 + 1, next.floor() as i64)
            } else {
                (next.ceil() as i64, self.phase.ceil() as i64 - 1)
            };
            let start = self.start.floor() as i64;
            // Wipe a place that the stretch does not hold, as the head passes its end.
            let also = |delay: &mut Delay, at: f64| {
                let at = (self.start + at).floor() as i64;
                delay.scale(at, erase);
                delay.scale(at + 1, erase);
            };
            for i in from..=to {
                let p = (i as f64).rem_euclid(self.len);
                if p >= self.len - self.seam {
                    // The part before the start that the seam fades into, and its fade-in.
                    also(delay, p - self.len);
                    also(delay, p - self.len - self.seam);
                }
                if p >= self.len - self.margin {
                    // The part after the end, up to the newest sample.
                    also(delay, p + self.margin);
                }
                delay.scale(start + p as i64, erase);
            }
        }
        self.phase = next.rem_euclid(self.len);
    }
}

/// The play head of Reverse, while Loop is off. It takes the stretch of one echo time that was
/// just recorded and plays it backwards, while the next stretch is recorded. Each stretch fades
/// in and out, so the joins do not click.
#[derive(Debug, Clone, Copy, Default)]
struct Backward {
    /// Where the stretch ends in the delay line: the place of the write head when it began.
    anchor: i64,
    /// The length of the stretch in samples, and how many of them have played.
    len: usize,
    played: usize,
}

impl Backward {
    /// The next sample, going backwards. A new stretch starts at the write head, with the echo
    /// time of that moment.
    #[inline]
    fn next(&mut self, delay: &Delay, seconds: f64, sample_rate: f64) -> f64 {
        if self.played >= self.len {
            self.anchor = delay.head() as i64;
            self.len = (seconds.max(MIN_LOOP_SECONDS) * sample_rate).round() as usize;
            self.played = 0;
        }
        let fade = (SEAM_SECONDS * sample_rate).min(self.len as f64 / 4.0);
        let from_edge = self.played.min(self.len - self.played) as f64;
        let value = delay.at((self.anchor - 1 - self.played as i64) as f64);
        self.played += 1;
        value * (from_edge / fade).min(1.0)
    }

    /// Start a new stretch at the next sample.
    fn restart(&mut self) {
        self.played = self.len;
    }
}

#[derive(Debug, Clone)]
pub struct Echo {
    high: Biquad,
    clip: Curve,
    low: Biquad,
    delay: Delay,
    delay_time: Param,
    /// The depth of the 0.7 Hz LFO.
    wow: Param,
    wow_lfo: Lfo,
    flutter_lfo: Lfo,
    /// How many samples in a row came in silent and were recorded as silence. Once that is
    /// more than the delay line holds, the whole echo is empty and there is nothing to work out.
    quiet: usize,
    /// 1, or 0 while Erase is held.
    erase: Param,
    level: Param,
    feedback: Param,
    /// The gain of Drive on the input.
    drive: Param,
    /// The frequencies of the two filters. They move once per quantum.
    lo_freq: Param,
    hi_freq: Param,
    /// The frequencies the filters have now.
    tuned: [f64; 2],
    /// The place in the quantum.
    count: u32,
    /// The tape loop, while Loop is on and while it fades out.
    tape: Option<Tape>,
    /// 1 while the tape loop plays, 0 for the echo.
    loop_mix: Param,
    /// The tape from before a loop that is still to wipe: the next position and how many samples.
    clean: (i64, usize),
    /// How many samples of the fade-in of the recording are left, after Loop turned off.
    fade_in: usize,
    /// The play head of Reverse.
    backward: Backward,
    /// 1 while the echo plays backwards, 0 while it plays forwards.
    reverse_mix: Param,
    /// The settings of the last update.
    last: Option<Settings>,
    /// Until this time the feedback follows Repeat. Infinity while held.
    hold_until: f64,
    sample_rate: f64,
}

impl Echo {
    pub fn new(sample_rate: f64) -> Self {
        let p = |v| Param::new(v, sample_rate);
        let slow = |v| Param::new(v, sample_rate / QUANTUM as f64);
        let (lo, hi) = (crate::state::LO_CUT_HZ, crate::state::HI_CUT_HZ);
        Echo {
            high: Biquad::new(Kind::Highpass, lo, -3.0, sample_rate),
            clip: Curve::from_index(2049, |b| (2.0 * (2.0 * b as f64 / 2048.0 - 1.0)).tanh() / 2.0),
            low: Biquad::new(Kind::Lowpass, hi, -3.0, sample_rate),
            // A tape loop reads up to one echo time back, with its seam and its margin.
            delay: Delay::new((2.0 * MAX_ECHO_SECONDS * sample_rate) as usize + 1),
            delay_time: p(0.0),
            wow: p(0.0),
            wow_lfo: Lfo::new(0.7, sample_rate),
            flutter_lfo: Lfo::new(5.3, sample_rate),
            // The delay line starts empty.
            quiet: usize::MAX / 2,
            erase: p(1.0),
            level: p(0.0),
            feedback: p(0.0),
            drive: p(1.0),
            lo_freq: slow(lo),
            hi_freq: slow(hi),
            tuned: [lo, hi],
            count: 0,
            tape: None,
            loop_mix: p(0.0),
            clean: (0, 0),
            fade_in: 0,
            backward: Backward::default(),
            reverse_mix: p(0.0),
            last: None,
            hold_until: 0.0,
            sample_rate,
        }
    }

    /// Move a value: at once the first time, then by a time constant.
    fn glide(param: &mut Param, first: bool, value: f64, now: f64, tau: f64) {
        param.cancel_from(now);
        if first {
            param.set_value_at(value, now);
        } else {
            param.set_target_at(value, now, tau);
        }
    }

    pub fn update(&mut self, s: Settings, now: f64) {
        let first = self.last.is_none();
        let old = self.last;
        let time_changed = old.is_none_or(|o| o.seconds != s.seconds);
        if time_changed {
            Self::glide(&mut self.delay_time, first, s.seconds, now, 0.1);
            // Above the longest time of the web app, the wobble stops growing.
            let depth = 0.0012 * (0.3 + 2.0 * s.seconds.min(echo_seconds(1.0)));
            Self::glide(&mut self.wow, first, depth, now, 0.1);
        }
        if old.is_none_or(|o| o.level != s.level) {
            Self::glide(&mut self.level, first, s.level, now, 0.02);
        }
        if old.is_none_or(|o| o.erase != s.erase) {
            Self::glide(&mut self.erase, first, if s.erase { 0.0 } else { 1.0 }, now, 0.004);
        }
        if old.is_none_or(|o| o.drive != s.drive) {
            let gain = 10f64.powf(DRIVE_DB * s.drive / 20.0);
            Self::glide(&mut self.drive, first, gain, now, 0.02);
        }
        if old.is_none_or(|o| o.lo_cut != s.lo_cut) {
            Self::glide(&mut self.lo_freq, first, s.lo_cut, now, 0.03);
        }
        if old.is_none_or(|o| o.hi_cut != s.hi_cut) {
            Self::glide(&mut self.hi_freq, first, s.hi_cut, now, 0.03);
        }
        if old.is_none_or(|o| o.reverse != s.reverse) {
            let mix = if s.reverse { 1.0 } else { 0.0 };
            Self::glide(&mut self.reverse_mix, first, mix, now, SEAM_SECONDS / 3.0);
            if s.reverse {
                // A new stretch starts from silence, as the backward echo fades in. When Reverse
                // turns off, the stretch plays on while it fades out.
                self.backward.restart();
            }
        }
        let was_looping = old.is_some_and(|o| o.looping);
        if s.looping && !was_looping {
            // The loop is as long as the echo time is now. It starts where the echo plays, so
            // the sound goes on with no step.
            let seconds = if first { s.seconds } else { self.delay_time.value() };
            let len = seconds.clamp(MIN_LOOP_SECONDS, MAX_ECHO_SECONDS) * self.sample_rate;
            let margin = MARGIN_SECONDS * self.sample_rate;
            let seam = (SEAM_SECONDS * self.sample_rate).min(len / 4.0);
            let head = self.delay.head() as i64;
            let start = head as f64 - len - margin;
            self.tape = Some(Tape { start, len, phase: margin, seam, margin });
            // The loop keeps only its stretch. The tape from before it must not come back when
            // Loop turns off with a longer echo time. So the older tape is wiped, a few samples
            // at a time. The seam needs the part just before the stretch. A fade-in leads to it.
            let fade_from = (start - 2.0 * seam).floor() as i64;
            let fade_len = seam.ceil() as i64;
            for k in 0..fade_len {
                self.delay.scale(fade_from + k, k as f64 / fade_len as f64);
            }
            let reach = ((MAX_ECHO_SECONDS + 2.0 * MARGIN_SECONDS) * self.sample_rate) as i64;
            self.clean = (head - reach, (fade_from - (head - reach)).max(0) as usize);
            self.loop_mix.cancel_from(now);
            if s.reverse && !first {
                // The backward echo plays another place of the tape, so it fades into the loop.
                self.loop_mix.set_target_at(1.0, now, SEAM_SECONDS / 3.0);
            } else {
                self.loop_mix.set_value_at(1.0, now);
            }
        } else if !s.looping && was_looping {
            self.loop_mix.cancel_from(now);
            self.loop_mix.set_target_at(0.0, now, SEAM_SECONDS / 3.0);
            // The recording goes on after the newest sample of the old tape. The two do not fit,
            // so the old tape fades out there and the recording fades in.
            let margin = self.margin();
            let head = self.delay.head() as i64;
            for k in 0..margin as i64 {
                self.delay.scale(head - margin as i64 + k, 1.0 - (k + 1) as f64 / margin as f64);
            }
            self.fade_in = margin;
            // The filters still hold the sound from before the loop. It must not ring out now.
            self.high.reset();
            self.low.reset();
            // The backward echo starts again from the end of the old tape.
            self.backward.restart();
        }
        self.last = Some(s);
        if time_changed || old.is_none_or(|o| o.repeat != s.repeat || o.held != s.held) {
            let ringing = s.held || now < self.hold_until;
            if s.held {
                self.hold_until = f64::INFINITY;
            } else if ringing {
                self.hold_until = now + 32.0;
            }
            self.feedback.cancel_from(now);
            if ringing {
                self.feedback.set_target_at(feedback(s.repeat), now, 0.03);
            }
            if !s.held {
                let fade = feedback(s.repeat).min(10f64.powf(-3.0 * s.seconds / 20.0));
                self.feedback.set_target_at(fade, if ringing { now + 8.0 } else { now }, 1.0);
            }
        }
    }

    /// The length of the tape loop in seconds, while Loop is on. One pass of the loop lasts the
    /// echo time, so the ratio of the two is the speed of the play head.
    pub fn loop_seconds(&self) -> Option<f64> {
        let looping = self.last.is_some_and(|s| s.looping);
        self.tape.filter(|_| looping).map(|tape| tape.len / self.sample_rate)
    }

    /// The tape between the end of a loop and the newest sample, in whole samples.
    fn margin(&self) -> usize {
        (MARGIN_SECONDS * self.sample_rate) as usize
    }

    /// Give the two filters the frequencies of Lo Cut and Hi Cut, if they moved.
    fn retune(&mut self, now: f64) {
        let lo = self.lo_freq.next(now);
        let hi = self.hi_freq.next(now);
        if lo != self.tuned[0] {
            self.high.retune(Kind::Highpass, lo, -3.0, self.sample_rate);
        }
        if hi != self.tuned[1] {
            self.low.retune(Kind::Lowpass, hi, -3.0, self.sample_rate);
        }
        self.tuned = [lo, hi];
    }

    /// One mono sample in, one out.
    #[inline]
    pub fn process(&mut self, input: f64, now: f64) -> f64 {
        if self.count == 0 {
            self.retune(now);
        }
        self.count = (self.count + 1) % QUANTUM;
        let wow = self.wow.next(now) * self.wow_lfo.sine();
        let flutter = 6e-5 * self.flutter_lfo.sine();
        self.wow_lfo.advance();
        self.flutter_lfo.advance();
        let time = self.delay_time.next(now);
        let erase = self.erase.next(now);
        let feedback = self.feedback.next(now);
        let gain = self.drive.next(now);
        let level = self.level.next(now);
        let mix = self.loop_mix.next(now);
        let reverse = self.reverse_mix.next(now);
        let looping = self.last.is_some_and(|s| s.looping);

        if self.clean.1 > 0 {
            let count = self.clean.1.min(CLEAN_STEP);
            for k in 0..count as i64 {
                self.delay.scale(self.clean.0 + k, 0.0);
            }
            self.clean = (self.clean.0 + count as i64, self.clean.1 - count);
        }
        let tape = match &mut self.tape {
            Some(tape) => {
                let value = tape.read(&self.delay, (wow + flutter) * self.sample_rate);
                // A longer echo time slows the play head down, and the pitch falls. Reverse
                // turns the head round: it slows down, stops and runs the other way.
                let rate = tape.len / (time.max(1e-3) * self.sample_rate);
                tape.advance(&mut self.delay, rate * (1.0 - 2.0 * reverse), erase);
                value
            }
            None => 0.0,
        };
        if looping {
            self.quiet = 0;
            // The tape loop: nothing is recorded, and the sound skips the filters and the clip.
            // A loop that began under the backward echo fades in over it.
            let heard = if mix < 1.0 {
                let before = self.backward.next(&self.delay, time, self.sample_rate);
                before + (tape - before) * mix
            } else {
                tape
            };
            return heard * erase * level;
        }
        if mix == 0.0 && self.tape.is_some() {
            self.tape = None;
        }
        // An empty echo with a silent input stays empty. This is the usual case when the echo
        // is not in use, and it skips most of the work. The values above still moved on.
        if self.quiet > self.delay.len()
            && input == 0.0
            && reverse == 0.0
            && self.tape.is_none()
            && self.fade_in == 0
        {
            self.delay.write(0.0);
            return 0.0;
        }

        let echo = if reverse < 1.0 {
            let seconds = (time + wow + flutter).clamp(0.0, MAX_ECHO_SECONDS);
            self.delay.read(seconds * self.sample_rate)
        } else {
            0.0
        };
        let echo = if reverse > 0.0 {
            let backward = self.backward.next(&self.delay, time, self.sample_rate);
            echo + (backward - echo) * reverse
        } else {
            echo
        };
        let looped = if mix > 0.0 { echo + (tape - echo) * mix } else { echo } * erase;
        let x = input * gain + looped * feedback;
        let mut y = self.low.process(self.clip.apply(self.high.process(x)));
        if self.fade_in > 0 {
            y *= 1.0 - self.fade_in as f64 / self.margin() as f64;
            self.fade_in -= 1;
        }
        // A sound far too quiet to hear is silence. Without this, a fading echo would shrink for
        // ever, and numbers that small are slow.
        if y.abs() < 1e-15 {
            y = 0.0;
        }
        self.quiet = if input == 0.0 && y == 0.0 { self.quiet.saturating_add(1) } else { 0 };
        self.delay.write(y);
        looped * level
    }

    pub fn reset(&mut self) {
        self.high.reset();
        self.low.reset();
        self.delay.reset();
        self.quiet = usize::MAX / 2;
        self.tape = None;
        self.loop_mix.reset(0.0);
        self.clean = (0, 0);
        self.fade_in = 0;
        self.backward = Backward::default();
        self.reverse_mix.reset(0.0);
        // The next update starts again from its settings, and takes a new loop if Loop is on.
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const SR: f64 = 48000.0;

    fn settings(seconds: f64) -> Settings {
        Settings::web_app(seconds, 0.6)
    }

    /// Feed an impulse and return the output.
    fn run(echo: &mut Echo, seconds: f64, during: impl Fn(&mut Echo, f64)) -> Vec<f64> {
        (0..(seconds * SR) as usize)
            .map(|n| {
                let t = n as f64 / SR;
                during(echo, t);
                echo.process(if n == 0 { 1.0 } else { 0.0 }, t)
            })
            .collect()
    }

    /// Run the echo. A tone of `freq` goes in for the first `tone` seconds. `changes` are settings
    /// to apply at their times, in order.
    fn play(
        echo: &mut Echo,
        freq: f64,
        tone: f64,
        seconds: f64,
        changes: &[(f64, Settings)],
    ) -> Vec<f64> {
        play_at(echo, 0.3, freq, tone, seconds, changes)
    }

    /// As [`play`], with a tone of peak `amp`.
    fn play_at(
        echo: &mut Echo,
        amp: f64,
        freq: f64,
        tone: f64,
        seconds: f64,
        changes: &[(f64, Settings)],
    ) -> Vec<f64> {
        let mut next = 0;
        (0..(seconds * SR) as usize)
            .map(|n| {
                let t = n as f64 / SR;
                while next < changes.len() && changes[next].0 <= t {
                    echo.update(changes[next].1, t);
                    next += 1;
                }
                echo.process(if t < tone { amp * (TAU * freq * t).sin() } else { 0.0 }, t)
            })
            .collect()
    }

    fn rms(v: &[f64]) -> f64 {
        (v.iter().map(|x| x * x).sum::<f64>() / v.len() as f64).sqrt()
    }

    /// The part of `v` from `from` to `to` seconds.
    fn span(v: &[f64], from: f64, to: f64) -> &[f64] {
        &v[(from * SR) as usize..(to * SR) as usize]
    }

    /// The pitch of `v`, from its rising zero crossings.
    fn pitch(v: &[f64]) -> f64 {
        let cross: Vec<usize> = (1..v.len()).filter(|&k| v[k - 1] <= 0.0 && v[k] > 0.0).collect();
        SR * (cross.len() - 1) as f64 / (cross[cross.len() - 1] - cross[0]) as f64
    }

    /// The times from the start to the end of a range, `step` seconds apart.
    trait Steps {
        fn step_by_seconds(self, step: f64) -> impl Iterator<Item = f64>;
    }

    impl Steps for std::ops::Range<f64> {
        fn step_by_seconds(self, step: f64) -> impl Iterator<Item = f64> {
            let count = ((self.end - self.start) / step) as usize;
            (0..count).map(move |i| self.start + i as f64 * step)
        }
    }

    /// The largest step from one sample to the next.
    fn step(v: &[f64]) -> f64 {
        v.windows(2).fold(0.0, |m, w| m.max((w[1] - w[0]).abs()))
    }

    #[test]
    fn an_impulse_comes_back_after_the_echo_time() {
        for seconds in [0.04, 0.23, 0.42, 0.84, 2.0] {
            let mut e = Echo::new(SR);
            e.update(settings(seconds), 0.0);
            let out = run(&mut e, 2.2, |_, _| {});
            let first = out.iter().position(|v| v.abs() > 1e-3).unwrap() as f64 / SR;
            assert!((first - seconds).abs() < 0.003, "{first} s, not {seconds} s");
        }
    }

    #[test]
    fn erase_empties_the_loop() {
        let mut e = Echo::new(SR);
        e.update(settings(0.04), 0.0);
        let out = run(&mut e, 2.0, |e, t| {
            if (t - 0.5).abs() < 0.5 / SR {
                e.update(Settings { erase: true, ..settings(0.04) }, t);
            }
            if (t - 1.0).abs() < 0.5 / SR {
                e.update(settings(0.04), t);
            }
        });
        let after = &out[(1.1 * SR) as usize..];
        assert!(after.iter().all(|v| v.abs() < 1e-6), "the loop still rings after Erase");
    }

    #[test]
    fn lo_cut_and_hi_cut_move_the_filters_of_the_loop() {
        // The first echo of a tone, with the filter at the default and moved over the tone.
        let first_echo = |freq: f64, s: Settings| {
            let mut e = Echo::new(SR);
            e.update(Settings { repeat: 0.0, ..s }, 0.0);
            rms(span(&play(&mut e, freq, 0.2, 0.5, &[]), 0.3, 0.4))
        };
        let plain = settings(0.2);
        let low = first_echo(100.0, plain);
        let low_cut = first_echo(100.0, Settings { lo_cut: 1000.0, ..plain });
        assert!(low_cut < 0.1 * low, "a Lo Cut at 1 kHz passes a 100 Hz tone: {low_cut} of {low}");
        let high = first_echo(4000.0, plain);
        let high_cut = first_echo(4000.0, Settings { hi_cut: 1000.0, ..plain });
        assert!(high_cut < 0.2 * high, "a Hi Cut at 1 kHz passes 4 kHz: {high_cut} of {high}");
    }

    #[test]
    fn a_filter_that_moves_while_the_echo_plays_does_not_click() {
        let mut e = Echo::new(SR);
        let s = Settings { repeat: 0.0, ..settings(0.1) };
        e.update(s, 0.0);
        let out = play(&mut e, 300.0, 2.0, 1.5, &[(0.5, Settings { lo_cut: 2000.0, ..s })]);
        let plain = step(span(&out, 0.3, 0.5));
        assert!(step(span(&out, 0.5, 1.5)) < 1.5 * plain, "the high-pass clicked as it moved");
    }

    /// How much of `v` is a tone of `freq`: the size of that tone.
    fn tone(v: &[f64], freq: f64) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (n, x) in v.iter().enumerate() {
            let w = TAU * freq * n as f64 / SR;
            re += x * w.cos();
            im += x * w.sin();
        }
        2.0 * re.hypot(im) / v.len() as f64
    }

    #[test]
    fn drive_makes_the_echo_louder_and_dirtier_and_keeps_it_bounded() {
        let run = |amp: f64, drive: f64| {
            let mut e = Echo::new(SR);
            e.update(Settings { drive, repeat: 0.8, ..settings(0.2) }, 0.0);
            play_at(&mut e, amp, 300.0, 1.0, 12.0, &[])
        };
        let level = |v: &[f64]| rms(span(v, 0.5, 1.0));
        // A quiet sound comes back much louder.
        let (clean, driven) = (run(0.02, 0.0), run(0.02, 1.0));
        assert!(level(&driven) > 4.0 * level(&clean), "Drive adds little to a quiet sound");
        // A loud sound is not quieter with Drive, and the clip holds it.
        let (clean, driven) = (run(0.5, 0.0), run(0.5, 1.0));
        assert!(level(&driven) > level(&clean), "Drive turns a loud echo down");
        let peak = driven.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        assert!(peak <= 0.6, "the clip holds the echo: {peak}");
        // It is dirtier: the third harmonic of the tone grows.
        let dirt = |v: &[f64]| tone(span(v, 0.5, 1.0), 900.0) / tone(span(v, 0.5, 1.0), 300.0);
        assert!(dirt(&driven) > 0.1 && dirt(&driven) > 2.0 * dirt(&clean), "{}", dirt(&driven));
        // Drive does not move the point where Repeat feeds itself: below it, the echo dies away.
        let (early, late) = (rms(span(&driven, 1.2, 2.2)), rms(span(&driven, 11.0, 12.0)));
        assert!(late < 0.05 * early, "the driven echo does not die away: {late} of {early}");
    }

    /// The balance of each of the first `count` repeats of a burst of noise: its level above
    /// 1 kHz over its level below, in dB.
    fn balance(s: Settings, count: usize) -> Vec<f64> {
        let mut e = Echo::new(SR);
        e.update(s, 0.0);
        let mut rng = crate::webaudio::Rng::new(7);
        let out: Vec<f64> = (0..((count + 2) as f64 * s.seconds * SR) as usize)
            .map(|n| {
                let t = n as f64 / SR;
                e.process(if t < 0.06 { 0.2 * (2.0 * rng.float() - 1.0) } else { 0.0 }, t)
            })
            .collect();
        let split = |kind: Kind| {
            let mut filters = [Biquad::new(kind, 1000.0, -3.0, SR); 2];
            out.iter()
                .map(|&x| {
                    let once = filters[0].process(x);
                    filters[1].process(once)
                })
                .collect::<Vec<f64>>()
        };
        let (low, high) = (split(Kind::Lowpass), split(Kind::Highpass));
        (1..=count)
            .map(|n| {
                let from = n as f64 * s.seconds;
                20.0 * (rms(span(&high, from, from + 0.1)) / rms(span(&low, from, from + 0.1)))
                    .log10()
            })
            .collect()
    }

    #[test]
    fn with_a_high_lo_cut_each_repeat_is_thinner_than_the_one_before() {
        let base = Settings { repeat: 0.8, ..settings(0.25) };
        // The echo of the web app gets darker as it repeats.
        let plain = balance(base, 5);
        assert!(plain.windows(2).all(|w| w[1] < w[0]), "{plain:?}");
        // With Lo Cut up, it climbs: every repeat has less below 1 kHz.
        for (lo_cut, climb) in [(800.0, 3.0), (1500.0, 8.0)] {
            for drive in [0.0, 0.7] {
                let thin = balance(Settings { lo_cut, hi_cut: 7000.0, drive, ..base }, 5);
                assert!(thin.windows(2).all(|w| w[1] > w[0]), "Lo Cut {lo_cut}: {thin:?}");
                assert!(thin[4] - thin[0] > climb, "Lo Cut {lo_cut}: {thin:?}");
                assert!(thin[0] > plain[0] + 5.0, "Lo Cut {lo_cut}: {thin:?} and {plain:?}");
            }
        }
    }

    #[test]
    fn at_drive_0_the_input_and_the_output_keep_their_level() {
        let mut e = Echo::new(SR);
        e.update(settings(0.2), 0.0);
        e.process(0.0, 0.0);
        assert_eq!(e.drive.value(), 1.0);
        assert_eq!(e.tuned, [150.0, 4800.0]);
    }

    /// An echo of 333 ms with a 100 Hz tone in it. The tone does not fit the loop a whole number
    /// of times, so the seam joins two different phases.
    fn looped(changes: &[(f64, Settings)], seconds: f64) -> Vec<f64> {
        let mut e = Echo::new(SR);
        e.update(Settings { repeat: 0.3, ..settings(0.333) }, 0.0);
        play(&mut e, 100.0, 1.0, seconds, changes)
    }

    fn looping(seconds: f64) -> Settings {
        Settings { looping: true, repeat: 0.3, ..settings(seconds) }
    }

    #[test]
    fn a_loop_goes_round_with_no_loss() {
        let out = looped(&[(1.0, looping(0.333))], 31.0);
        let (early, late) = (rms(span(&out, 2.0, 3.0)), rms(span(&out, 30.0, 31.0)));
        assert!(early > 0.01, "the loop holds the tone: {early}");
        assert!((late / early - 1.0).abs() < 0.01, "the loop went from {early} to {late}");
    }

    #[test]
    fn a_loop_takes_no_new_sound() {
        let quiet = looped(&[(0.5, looping(0.333))], 3.0);
        let mut e = Echo::new(SR);
        e.update(Settings { repeat: 0.3, ..settings(0.333) }, 0.0);
        // The same tone, but it goes on after Loop turns on.
        let mut busy = play(&mut e, 100.0, 0.5, 0.5, &[]);
        e.update(looping(0.333), 0.5);
        busy.extend((0..(2.5 * SR) as usize).map(|n| e.process(0.3, 0.5 + n as f64 / SR)));
        let worst = quiet.iter().zip(&busy).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        assert!(worst < 1e-12, "sound entered the loop: {worst}");
    }

    #[test]
    fn a_loop_at_twice_the_time_plays_an_octave_lower() {
        // The tone fits this loop 33 times, so the seam does not disturb the count of its waves.
        let mut e = Echo::new(SR);
        e.update(Settings { repeat: 0.3, ..settings(0.33) }, 0.0);
        let out = play(&mut e, 100.0, 1.0, 6.0, &[(1.0, looping(0.33)), (2.0, looping(0.66))]);
        let (before, after) = (pitch(span(&out, 1.2, 1.9)), pitch(span(&out, 4.0, 6.0)));
        assert!((before - 100.0).abs() < 1.0, "{before} Hz");
        assert!((after - 50.0).abs() < 1.0, "{after} Hz");
    }

    #[test]
    fn a_loop_keeps_the_length_of_its_tape() {
        let mut e = Echo::new(SR);
        e.update(Settings { repeat: 0.3, ..settings(0.42) }, 0.0);
        assert_eq!(e.loop_seconds(), None);
        let changes = [(1.0, looping(0.42)), (2.0, looping(0.8))];
        play(&mut e, 100.0, 1.0, 3.0, &changes);
        let tape = e.loop_seconds().expect("Loop is on");
        assert!((tape - 0.42).abs() < 1e-9, "the tape is {tape} s");
        e.update(Settings { repeat: 0.3, ..settings(0.8) }, 3.0);
        assert_eq!(e.loop_seconds(), None, "Loop is off while the tape fades out");
    }

    #[test]
    fn erase_wipes_a_loop_in_one_turn() {
        let erase = Settings { erase: true, ..looping(0.333) };
        let out = looped(&[(1.0, looping(0.333)), (2.0, erase), (2.4, looping(0.333))], 4.0);
        assert!(rms(span(&out, 1.5, 2.0)) > 0.01);
        let after = rms(span(&out, 3.0, 4.0));
        assert!(after < 1e-4, "the loop still holds {after}");
    }

    #[test]
    fn a_short_press_of_erase_cuts_a_gap_in_a_loop() {
        let erase = Settings { erase: true, ..looping(0.333) };
        let out = looped(&[(1.0, looping(0.333)), (2.0, erase), (2.1, looping(0.333))], 4.0);
        let full = rms(span(&out, 1.2, 1.9));
        let after = rms(span(&out, 3.0, 4.0));
        assert!(after > 0.5 * full && after < 0.95 * full, "{after} of {full}");
    }

    #[test]
    fn the_echo_fades_again_after_loop_turns_off() {
        let off = Settings { repeat: 0.3, ..settings(0.333) };
        let out = looped(&[(1.0, looping(0.333)), (3.0, off)], 7.0);
        let (held, after) = (rms(span(&out, 2.0, 3.0)), rms(span(&out, 6.0, 7.0)));
        assert!(after < 0.01 * held, "the echo still rings: {after} of {held}");
    }

    #[test]
    fn a_wiped_loop_stays_silent_after_loop_turns_off() {
        let erase = Settings { erase: true, ..looping(0.333) };
        let off = Settings { repeat: 0.3, ..settings(0.333) };
        let changes = [(1.0, looping(0.333)), (2.0, erase), (2.4, looping(0.333)), (3.0, off)];
        let out = looped(&changes, 5.0);
        let peak = span(&out, 2.6, 5.0).iter().fold(0.0f64, |m, v| m.max(v.abs()));
        assert!(peak < 1e-4, "sound came back after the loop was wiped: {peak}");
    }

    #[test]
    fn a_wiped_loop_stays_silent_at_a_longer_time() {
        let erase = Settings { erase: true, ..looping(0.333) };
        let off = Settings { repeat: 0.3, ..settings(0.666) };
        let changes = [
            (1.0, looping(0.333)),
            (2.0, erase),
            (2.4, looping(0.333)),
            (2.5, looping(0.666)),
            (3.5, off),
        ];
        let out = looped(&changes, 6.0);
        let peak = span(&out, 2.6, 6.0).iter().fold(0.0f64, |m, v| m.max(v.abs()));
        assert!(peak < 1e-4, "sound from before the loop came back: {peak}");
    }

    #[test]
    fn a_wiped_backward_loop_stays_silent() {
        let on = Settings { reverse: true, ..looping(0.333) };
        let erase = Settings { erase: true, ..on };
        for seconds in [0.333, 0.666] {
            let longer = Settings { reverse: true, ..looping(seconds) };
            let off = Settings { repeat: 0.3, reverse: true, ..settings(seconds) };
            let changes = [(1.0, on), (2.0, erase), (2.4, on), (2.5, longer), (3.5, off)];
            let out = looped(&changes, 6.0);
            assert!(rms(span(&out, 1.5, 2.0)) > 0.01, "the backward loop plays");
            let peak = span(&out, 2.6, 6.0).iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!(peak < 1e-4, "at {seconds} s, sound came back after the wipe: {peak}");
        }
    }

    #[test]
    fn the_sound_from_before_a_loop_does_not_come_back() {
        // The loop holds 333 ms. With the time doubled, the echo reads 666 ms back when Loop
        // turns off. The first half of that is older than the loop, so it must be silent.
        let off = Settings { repeat: 0.3, ..settings(0.666) };
        let out = looped(&[(1.0, looping(0.333)), (2.0, looping(0.666)), (3.5, off)], 5.0);
        let held = rms(span(&out, 1.2, 1.9));
        let old = rms(span(&out, 3.53, 3.8));
        assert!(old < 1e-3 * held, "old sound came back: {old} of {held}");
        assert!(rms(span(&out, 3.9, 4.1)) > 0.3 * held, "the loop plays on as an echo");
        let plain = step(span(&out, 0.5, 0.9));
        let worst = step(span(&out, 3.45, 5.0));
        assert!(worst < 4.0 * plain, "a click after Loop turned off: {worst}, not {plain}");
    }

    /// Run the echo on a tone of 500 Hz whose level follows `envelope` for the first `tone`
    /// seconds.
    fn shaped(
        echo: &mut Echo,
        envelope: impl Fn(f64) -> f64,
        tone: f64,
        seconds: f64,
        changes: &[(f64, Settings)],
    ) -> Vec<f64> {
        let mut next = 0;
        (0..(seconds * SR) as usize)
            .map(|n| {
                let t = n as f64 / SR;
                while next < changes.len() && changes[next].0 <= t {
                    echo.update(changes[next].1, t);
                    next += 1;
                }
                let x = if t < tone { 0.3 * envelope(t) * (TAU * 500.0 * t).sin() } else { 0.0 };
                echo.process(x, t)
            })
            .collect()
    }

    #[test]
    fn with_reverse_a_rising_sound_comes_back_falling() {
        // A tone that rises for 200 ms. The echo time is 250 ms and Repeat is at 0.
        let run = |reverse: bool| {
            let mut e = Echo::new(SR);
            e.update(Settings { reverse, repeat: 0.0, ..settings(0.25) }, 0.0);
            shaped(&mut e, |t| t / 0.2, 0.2, 0.6, &[])
        };
        let forward = run(false);
        assert!(rms(span(&forward, 0.27, 0.32)) < 0.5 * rms(span(&forward, 0.39, 0.44)));
        // Backwards, the stretch from 0 to 250 ms plays from its end: silence, then the fall.
        let backward = run(true);
        let (first, last) = (rms(span(&backward, 0.31, 0.36)), rms(span(&backward, 0.43, 0.48)));
        assert!(first > 0.02, "the backward echo is missing: {first}");
        assert!(last < 0.5 * first, "the backward echo does not fall: {first} then {last}");
        assert!(rms(span(&backward, 0.0, 0.25)) < 1e-6, "nothing plays before the first stretch");
    }

    #[test]
    fn a_backward_echo_repeats_and_dies_away() {
        let mut e = Echo::new(SR);
        e.update(Settings { reverse: true, repeat: 0.5, ..settings(0.25) }, 0.0);
        let out = shaped(&mut e, |_| 1.0, 0.2, 6.0, &[]);
        let (first, second) = (rms(span(&out, 0.25, 0.5)), rms(span(&out, 0.5, 0.75)));
        assert!(second > 0.2 * first && second < first, "{first} then {second}");
        assert!(rms(span(&out, 5.0, 6.0)) < 0.01 * first, "the backward echo does not die away");
    }

    #[test]
    fn reverse_does_not_click() {
        let base = Settings { repeat: 0.3, ..settings(0.333) };
        let mut e = Echo::new(SR);
        e.update(base, 0.0);
        let reverse = Settings { reverse: true, ..base };
        let out = play(&mut e, 100.0, 3.0, 4.0, &[(1.0, reverse), (2.5, base)]);
        let plain = step(span(&out, 0.5, 0.9));
        for (what, from, to) in [
            ("Reverse turned on", 0.95, 1.2),
            ("a backward stretch ended", 1.2, 2.45),
            ("Reverse turned off", 2.45, 3.0),
        ] {
            let worst = step(span(&out, from, to));
            assert!(worst < 4.0 * plain, "a click when {what}: {worst}, the tone steps {plain}");
        }
    }

    #[test]
    fn a_loop_runs_backwards_with_reverse() {
        // The level of the tone rises over each 300 ms, so the loop holds one rise.
        let run = |reverse: bool| {
            let base = Settings { repeat: 0.0, ..settings(0.3) };
            let mut e = Echo::new(SR);
            e.update(base, 0.0);
            let on = Settings { looping: true, ..base };
            let changes = [(1.2, on), (1.8, Settings { reverse, ..on })];
            shaped(&mut e, |t| (t % 0.3) / 0.3, 1.2, 3.0, &changes)
        };
        // Forwards, each turn of the loop rises.
        let forward = run(false);
        assert!(rms(span(&forward, 2.44, 2.50)) < 0.6 * rms(span(&forward, 2.60, 2.66)));
        // Backwards, each turn falls. The loop has the same level.
        let backward = run(true);
        let turns = |v: &[f64]| rms(span(v, 2.1, 3.0));
        assert!((turns(&backward) / turns(&forward) - 1.0).abs() < 0.05);
        let level = |from: f64| rms(span(&backward, from, from + 0.05));
        let (low, high) = (2.1..2.7)
            .step_by_seconds(0.01)
            .map(level)
            .fold((f64::MAX, 0.0f64), |m, v| (m.0.min(v), m.1.max(v)));
        assert!(low < 0.4 * high, "the backward loop has no rise and fall: {low} to {high}");
        // After the loudest place of a turn, a forward loop drops at once and a backward loop
        // has just risen at once. So look at what comes before the loudest place.
        let loudest = |v: &[f64]| {
            (2.2..2.5)
                .step_by_seconds(0.005)
                .map(|t| (t, rms(span(v, t, t + 0.03))))
                .fold((0.0, 0.0f64), |m, x| if x.1 > m.1 { x } else { m })
                .0
        };
        let (peak_f, peak_b) = (loudest(&forward), loudest(&backward));
        let before = |v: &[f64], t: f64| rms(span(v, t - 0.12, t - 0.09));
        let after = |v: &[f64], t: f64| rms(span(v, t + 0.09, t + 0.12));
        assert!(before(&forward, peak_f) > 2.0 * after(&forward, peak_f), "forward loop");
        assert!(after(&backward, peak_b) > 2.0 * before(&backward, peak_b), "backward loop");
    }

    #[test]
    fn reverse_and_loop_together_do_not_click() {
        let base = Settings { repeat: 0.3, reverse: true, ..settings(0.333) };
        let mut e = Echo::new(SR);
        e.update(base, 0.0);
        let on = Settings { looping: true, ..base };
        let changes = [
            (1.0, on),
            (2.0, Settings { reverse: false, ..on }),
            (2.5, on),
            (3.0, base),
            (4.0, Settings { reverse: false, ..base }),
        ];
        let out = play(&mut e, 100.0, 1.0, 5.0, &changes);
        // The steps of the tone itself, in the loop.
        let plain = step(span(&out, 1.1, 1.2));
        for (what, from, to) in [
            ("Loop turned on under Reverse", 0.95, 1.1),
            ("the backward loop went round", 1.1, 1.95),
            ("Reverse turned off in the loop", 1.95, 2.45),
            ("Reverse turned on in the loop", 2.45, 2.95),
            ("Loop turned off under Reverse", 2.95, 3.95),
            ("Reverse turned off", 3.95, 5.0),
        ] {
            let worst = step(span(&out, from, to));
            assert!(worst < 4.0 * plain, "a click when {what}: {worst}, the tone steps {plain}");
        }
    }

    #[test]
    fn a_loop_does_not_click() {
        let erase = Settings { erase: true, ..looping(0.333) };
        let off = Settings { repeat: 0.3, ..settings(0.333) };
        let changes = [(1.0, looping(0.333)), (3.0, erase), (3.05, looping(0.333)), (5.0, off)];
        let out = looped(&changes, 6.0);
        // The steps of the tone itself, in the plain echo before the loop.
        let plain = step(span(&out, 0.5, 0.9));
        for (what, from, to) in [
            ("Loop turned on", 0.95, 1.05),
            ("the seam passed", 1.05, 2.9),
            ("Erase was pressed", 2.95, 3.2),
            ("Loop turned off", 4.95, 6.0),
        ] {
            let worst = step(span(&out, from, to));
            assert!(worst < 4.0 * plain, "a click when {what}: {worst}, the tone steps {plain}");
        }
    }
}
