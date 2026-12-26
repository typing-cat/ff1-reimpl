//! Helpers that stay: starting threads anew for every picture took three
//! quarters of the time of FFVI's view from the air.
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};

type Job = &'static (dyn Fn() + Sync);
#[derive(Default)]
struct Desk {
    job: Option<Job>,
    /// Which job it is, so that nobody takes the same one twice.
    round: u64,
    busy: usize,
    failed: bool,
}
struct Crew {
    desk: Mutex<Desk>,
    go: Condvar,
    done: Condvar,
    turn: Mutex<()>,
}
static CREW: OnceLock<Crew> = OnceLock::new();

fn desk(c: &Crew) -> MutexGuard<'_, Desk> {
    c.desk.lock().unwrap_or_else(|e| e.into_inner())
}
/// How many work at once, the caller included.
pub fn hands() -> usize {
    static N: OnceLock<usize> = OnceLock::new();
    *N.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()).min(4))
}
fn help(c: &'static Crew) {
    let mut seen = 0;
    let mut d = desk(c);
    loop {
        match d.job {
            Some(job) if d.round != seen => {
                seen = d.round;
                d.busy += 1;
                drop(d);
                let ok = catch_unwind(AssertUnwindSafe(job)).is_ok();
                d = desk(c);
                d.busy -= 1;
                d.failed |= !ok;
                c.done.notify_all();
            }
            _ => d = c.go.wait(d).unwrap_or_else(|e| e.into_inner()),
        }
    }
}
/// Runs `job` on the caller and on whoever is free, and returns when all of
/// them are through; the job itself hands out the pieces until none is left.
pub fn all(job: &(dyn Fn() + Sync)) {
    if hands() == 1 {
        return job();
    }
    let c = CREW.get_or_init(|| Crew { desk: Mutex::default(), go: Condvar::new(), done: Condvar::new(), turn: Mutex::new(()) });
    static HIRED: OnceLock<()> = OnceLock::new();
    HIRED.get_or_init(|| {
        for _ in 1..hands() {
            // One helper fewer if the system has no room for it.
            let _ = std::thread::Builder::new().name("helper".into()).spawn(move || help(c));
        }
    });
    // Someone else's picture is being worked on (or this is a piece of one).
    let Ok(_turn) = c.turn.try_lock() else { return job() };
    // SAFETY: the job is taken off the desk again below, and everyone who took
    // it is waited for, before this function returns or unwinds.
    let lasting: Job = unsafe { std::mem::transmute::<&(dyn Fn() + Sync), Job>(job) };
    {
        let mut d = desk(c);
        d.job = Some(lasting);
        d.round += 1;
        d.failed = false;
    }
    c.go.notify_all();
    let mine = catch_unwind(AssertUnwindSafe(job));
    let mut d = desk(c);
    d.job = None;
    while d.busy > 0 {
        d = c.done.wait(d).unwrap_or_else(|e| e.into_inner());
    }
    let failed = d.failed;
    drop(d);
    drop(_turn);
    if let Err(e) = mine {
        resume_unwind(e);
    }
    assert!(!failed, "a helper failed");
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    #[test]
    fn every_piece_once() {
        for round in 0..2000 {
            let (next, sum) = (AtomicUsize::new(0), AtomicUsize::new(0));
            super::all(&|| loop {
                let k = next.fetch_add(1, SeqCst);
                if k >= 12 {
                    break;
                }
                if k == 5 && round % 100 == 0 {
                    // A job within a job is done by its own caller.
                    super::all(&|| {});
                }
                sum.fetch_add(k + round, SeqCst);
            });
            assert_eq!(sum.load(SeqCst), 66 + 12 * round);
        }
    }
    #[test]
    fn a_failure_is_passed_on() {
        assert!(std::panic::catch_unwind(|| super::all(&|| panic!("on purpose"))).is_err());
        super::all(&|| {});
    }
}
