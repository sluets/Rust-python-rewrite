//! Opt-in startup measurements with one shared clock origin. The event
//! thread reports its stages after the first successful swap.
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

struct Stage {
    name: &'static str,
    duration: Duration,
    elapsed: Duration,
}

struct Profile {
    mode: &'static str,
    start: Instant,
    last: Instant,
    stages: Vec<Stage>,
    counts: Vec<(&'static str, usize)>,
    glyph_time: Duration,
    glyph_count: usize,
}

thread_local! {
    static ACTIVE: RefCell<Option<Profile>> = const { RefCell::new(None) };
}

pub fn begin(mode: &'static str, start: Instant) {
    start_profile(mode, start, start);
    stage("arguments");
}

fn start_profile(mode: &'static str, start: Instant, last: Instant) {
    ACTIVE.with(|active| {
        *active.borrow_mut() = Some(Profile {
            mode,
            start,
            last,
            stages: Vec::new(),
            counts: Vec::new(),
            glyph_time: Duration::ZERO,
            glyph_count: 0,
        });
    });
}

/// Startup workers share the origin, but their stage durations overlap the
/// event thread. Each worker reports only its own measurements.
pub fn spawn<T: Send + 'static>(
    name: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> std::io::Result<std::thread::JoinHandle<T>> {
    let profile = ACTIVE.with(|active| active.borrow().as_ref().map(|p| (p.mode, p.start)));
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            if let Some((mode, start)) = profile {
                start_profile(mode, start, Instant::now());
            }
            let result = work();
            if let Some(profile) = ACTIVE.with(|active| active.take()) {
                profile.report();
            }
            result
        })
}

pub fn enabled() -> bool {
    ACTIVE.with(|active| active.borrow().is_some())
}

pub fn origin() -> Option<Instant> {
    ACTIVE.with(|active| active.borrow().as_ref().map(|profile| profile.start))
}

pub fn catalog_ready(origin: Option<Instant>, applied: Instant) {
    if enabled() {
        stage("catalog_ready");
    } else if let Some(origin) = origin {
        let now = Instant::now();
        eprintln!(
            "startup mode=applications stage=catalog_ready duration_us={} total_us={}",
            (now - applied).as_micros(),
            (now - origin).as_micros()
        );
    }
}

/// Consecutive stages partition startup time. Nested SQLite and glyph
/// measurements are included in their parent stages.
pub fn stage(name: &'static str) {
    ACTIVE.with(|active| {
        if let Some(profile) = active.borrow_mut().as_mut() {
            let now = Instant::now();
            profile.stages.push(Stage {
                name,
                duration: now - profile.last,
                elapsed: now - profile.start,
            });
            profile.last = now;
        }
    });
}

pub fn count(name: &'static str, value: usize) {
    ACTIVE.with(|active| {
        if let Some(profile) = active.borrow_mut().as_mut() {
            profile.counts.push((name, value));
        }
    });
}

pub fn sqlite<T>(call: impl FnOnce() -> T) -> T {
    let start = enabled().then(Instant::now);
    let result = call();
    if let Some(start) = start {
        let end = Instant::now();
        ACTIVE.with(|active| {
            if let Some(profile) = active.borrow_mut().as_mut() {
                profile.stages.push(Stage {
                    name: "sqlite",
                    duration: end - start,
                    elapsed: end - profile.start,
                });
            }
        });
    }
    result
}

pub fn glyph(start: Instant) {
    ACTIVE.with(|active| {
        if let Some(profile) = active.borrow_mut().as_mut() {
            profile.glyph_time += start.elapsed();
            profile.glyph_count += 1;
        }
    });
}

pub fn finish() -> Instant {
    stage("first_swap");
    let profile = ACTIVE
        .with(|active| active.take())
        .expect("active startup profile");
    profile.report();
    profile.start
}

impl Profile {
    fn report(&self) {
        let mode = self.mode;
        for step in &self.stages {
            eprintln!(
                "startup mode={mode} stage={} duration_us={} total_us={}",
                step.name,
                step.duration.as_micros(),
                step.elapsed.as_micros()
            );
        }
        for (name, value) in &self.counts {
            eprintln!("startup mode={mode} {name}={value}");
        }
        if self.glyph_count != 0 {
            eprintln!(
                "startup mode={mode} glyph_preparation_us={} glyph_requests={}",
                self.glyph_time.as_micros(),
                self.glyph_count
            );
        }
    }
}

pub fn presented(start: Instant, clock: Option<u32>, seconds: u64, nanos: u32) {
    // Map the compositor's monotonic timestamp onto the Instant timeline.
    // Feedback receipt is a separate metric and can be later than presentation.
    let elapsed = start.elapsed();
    let mut now = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: now is writable for the duration of this read-only clock query.
    if clock == Some(libc::CLOCK_MONOTONIC as u32)
        && nanos < 1_000_000_000
        && unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now) } == 0
        && let Some(origin) = Duration::new(now.tv_sec as u64, now.tv_nsec as u32)
            .checked_sub(elapsed)
        // Some compositors report a presentation timestamp marginally ahead
        // of feedback receipt. Subtract the clock origin, not the callback.
        && let Some(presented) = Duration::new(seconds, nanos).checked_sub(origin)
    {
        eprintln!(
            "startup presentation_us={} feedback_us={}",
            presented.as_micros(),
            elapsed.as_micros()
        );
    } else {
        eprintln!(
            "startup presentation=unavailable feedback_us={}",
            elapsed.as_micros()
        );
    }
}

#[test]
fn profiling_is_opt_in_and_ends_at_the_first_swap() {
    assert!(!enabled());
    let start = Instant::now();
    begin("launcher", start);
    assert!(enabled());
    assert_eq!(sqlite(|| 42), 42);
    assert_eq!(finish(), start);
    assert!(!enabled());
}
