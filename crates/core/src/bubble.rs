//! The bubble Windows shows when the volume or the brightness changes. Keys never get as far as Windows, but a gesture
//! on the touchpad, a button on a headset or a brightness key the firmware handles by itself does, and then both the
//! bubble and the pill would have something to say.
use std::time::{Duration, Instant};

/// Windows uses the same window for the brightness and more. It is about the volume when that changed at the same time.
/// The brightness is noticed by polling, so it may be seen a little after the window itself.
const TOGETHER: Duration = Duration::from_millis(800);
/// A gesture goes on for a while, and at its end, all the way up or down, nothing changes any more.
const GOES_ON: Duration = Duration::from_millis(1500);

/// Which of the two a bubble is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Changed {
    Volume,
    Brightness,
}

/// Which of the two comes first is up to chance, so both are remembered.
#[derive(Debug, Default)]
pub struct Bubble {
    volume: Option<Instant>,
    brightness: Option<Instant>,
    window: Option<Instant>,
    /// When the pill last took over.
    taken: Option<Instant>,
    /// What the pill last took over for.
    kind: Option<Changed>,
}
impl Bubble {
    /// The volume has changed. `true` when the pill should say so, and not Windows.
    pub fn volume(&mut self, now: Instant) -> bool {
        self.volume = Some(now);
        self.brightness = None;
        let ours = self.take(now);
        if ours {
            self.kind = Some(Changed::Volume);
        }
        ours
    }
    /// The brightness has changed, by a key on the laptop or the like. `true` when the pill should say so, and not Windows.
    pub fn brightness(&mut self, now: Instant) -> bool {
        self.brightness = Some(now);
        self.volume = None;
        let ours = self.take(now);
        if ours {
            self.kind = Some(Changed::Brightness);
        }
        ours
    }
    /// Windows has shown its window. `true` when that is about the volume.
    pub fn window(&mut self, now: Instant) -> bool {
        self.window_kind(now) == Some(Changed::Volume)
    }
    /// Windows has shown its window. Which change it is about, when the pill has taken over.
    pub fn window_kind(&mut self, now: Instant) -> Option<Changed> {
        self.window = Some(now);
        let within = |t: Option<Instant>, d| t.is_some_and(|t| now.saturating_duration_since(t) <= d);
        let (v, b) = (within(self.volume, TOGETHER), within(self.brightness, TOGETHER));
        if v || b {
            self.kind = Some(if v && (!b || self.volume >= self.brightness) { Changed::Volume } else { Changed::Brightness });
        } else if !within(self.taken, GOES_ON) {
            self.kind = None;
        }
        if self.take(now) {
            self.kind
        } else {
            None
        }
    }
    /// Like `window_kind`, but when `fallback_brightness` is true (such as when brightness is already pinned
    /// at 0% or 100% so the level doesn't move), treats an unmatched OSD window as Brightness so Windows'
    /// bubble stays hidden and Smooth's brightness pill shows.
    pub fn window_kind_or_brightness(&mut self, now: Instant, fallback_brightness: bool) -> Option<Changed> {
        if let Some(kind) = self.window_kind(now) {
            return Some(kind);
        }
        if fallback_brightness {
            self.kind = Some(Changed::Brightness);
            self.taken = Some(now);
            return Some(Changed::Brightness);
        }
        None
    }
    fn take(&mut self, now: Instant) -> bool {
        let within = |t: Option<Instant>, d| t.is_some_and(|t| now.saturating_duration_since(t) <= d);
        let changed = |t: Option<Instant>| within(t, TOGETHER);
        let ours = (changed(self.volume) || changed(self.brightness)) && within(self.window, TOGETHER) || within(self.taken, GOES_ON);
        if ours {
            self.taken = Some(now);
        }
        ours
    }
}
