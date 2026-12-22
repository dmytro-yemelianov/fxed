//! A Web Audio `AudioParam` automation timeline.
//!
//! Supports the two event types pfxr uses: `setValueAtTime` and
//! `linearRampToValueAtTime`. When two events share a timestamp the later
//! one wins, which is what produces pfxr's sustain-punch discontinuity.

use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EventKind {
    SetValue,
    LinearRamp,
}

#[derive(Clone, Copy, Debug)]
struct Event {
    kind: EventKind,
    value: f64,
    time: f64,
}

/// A scheduled parameter curve.
#[derive(Clone, Debug)]
pub struct Automation {
    initial: f64,
    events: Vec<Event>,
}

impl Automation {
    /// Create a timeline holding `initial` until the first event.
    #[must_use]
    pub fn new(initial: f64) -> Self {
        Self {
            initial,
            events: Vec::new(),
        }
    }

    /// Schedule an instantaneous jump.
    pub fn set_value_at_time(&mut self, value: f64, time: f64) {
        self.events.push(Event {
            kind: EventKind::SetValue,
            value,
            time,
        });
    }

    /// Schedule a linear ramp ending at `time`.
    pub fn linear_ramp_to_value_at_time(&mut self, value: f64, time: f64) {
        self.events.push(Event {
            kind: EventKind::LinearRamp,
            value,
            time,
        });
    }

    /// Evaluate the curve.
    #[must_use]
    pub fn value_at(&self, time: f64) -> f64 {
        if self.events.is_empty() {
            return self.initial;
        }

        // Find the last event at or before `time`. Later events win ties,
        // which is how setValueAtTime overrides a ramp arriving at the same
        // instant.
        let mut prev_index: Option<usize> = None;
        for (i, e) in self.events.iter().enumerate() {
            if e.time <= time {
                prev_index = Some(i);
            } else {
                break;
            }
        }

        let Some(prev_index) = prev_index else {
            // Before the first event. A ramp interpolates from the initial
            // value; a jump holds the initial value.
            let first = self.events[0];
            return match first.kind {
                EventKind::LinearRamp => lerp(self.initial, first.value, 0.0, first.time, time),
                EventKind::SetValue => self.initial,
            };
        };

        let prev = self.events[prev_index];

        // If the next event is a ramp, interpolate toward it.
        if let Some(next) = self.events.get(prev_index + 1) {
            if next.kind == EventKind::LinearRamp {
                return lerp(prev.value, next.value, prev.time, next.time, time);
            }
        }

        prev.value
    }
}

/// Linear interpolation guarded against a zero-length interval.
fn lerp(from: f64, to: f64, start: f64, end: f64, at: f64) -> f64 {
    let span = end - start;
    if span <= 0.0 {
        return to;
    }
    let t = ((at - start) / span).clamp(0.0, 1.0);
    from + (to - from) * t
}

#[cfg(test)]
mod tests {
    use super::Automation;

    #[test]
    fn holds_the_initial_value_before_any_event() {
        let a = Automation::new(0.25);
        assert!((a.value_at(0.0) - 0.25).abs() < 1e-12);
    }

    #[test]
    fn linear_ramp_interpolates_between_events() {
        let mut a = Automation::new(0.0);
        a.set_value_at_time(0.0, 0.0);
        a.linear_ramp_to_value_at_time(1.0, 1.0);
        assert!((a.value_at(0.0) - 0.0).abs() < 1e-12);
        assert!((a.value_at(0.5) - 0.5).abs() < 1e-12);
        assert!((a.value_at(1.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn value_is_held_after_the_last_event() {
        let mut a = Automation::new(0.0);
        a.linear_ramp_to_value_at_time(1.0, 1.0);
        assert!((a.value_at(5.0) - 1.0).abs() < 1e-12);
    }

    /// pfxr's envelope: ramp to 1-punch, jump to 1, ramp back to 1-punch,
    /// then ramp to 0. Two events share the timestamp `attack`.
    #[test]
    fn reproduces_the_pfxr_punch_discontinuity() {
        let punch = 0.4;
        let attack = 0.1;
        let sustain = 0.2;
        let decay = 0.3;

        let mut a = Automation::new(0.0);
        a.set_value_at_time(0.0, 0.0);
        a.linear_ramp_to_value_at_time(1.0 - punch, attack);
        a.set_value_at_time(1.0, attack);
        a.linear_ramp_to_value_at_time(1.0 - punch, attack + sustain);
        a.linear_ramp_to_value_at_time(0.0, attack + sustain + decay);

        // Just before the attack ends, we are still on the rising ramp.
        let before = a.value_at(attack - 1e-6);
        assert!((before - (1.0 - punch)).abs() < 1e-3, "got {before}");

        // At the attack instant the setValueAtTime jump wins.
        assert!((a.value_at(attack) - 1.0).abs() < 1e-9);

        // Midway through sustain we are descending from 1 to 1-punch.
        let mid = a.value_at(attack + sustain / 2.0);
        assert!(mid > 1.0 - punch && mid < 1.0, "got {mid}");

        // End of sustain.
        assert!((a.value_at(attack + sustain) - (1.0 - punch)).abs() < 1e-9);

        // End of decay.
        assert!(a.value_at(attack + sustain + decay).abs() < 1e-9);
    }

    #[test]
    fn zero_length_ramp_does_not_divide_by_zero() {
        let mut a = Automation::new(0.0);
        a.set_value_at_time(0.0, 0.5);
        a.linear_ramp_to_value_at_time(1.0, 0.5);
        let v = a.value_at(0.5);
        assert!(v.is_finite(), "got {v}");
    }
}
