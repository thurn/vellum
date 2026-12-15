//! Faults that tests make happen once, to check how the session recovers from them. Only tests
//! call this module. It is public, not behind `#[cfg(test)]`, because the tests under `tests/`
//! and the client's tests call it, and neither can see a `pub(crate)` item.
//!
//! A fault is armed on the calling thread and carried to the game thread of the next game that
//! thread starts, so tests running in parallel in one process never set off each other's faults.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use crate::replay::Entry;

type BeforePlay = Box<dyn FnOnce() + Send>;

/// A guard that releases a spinning test fault when dropped or explicitly released, so tests
/// never leave background threads spinning after they finish.
pub struct SpinGuard {
    started: Receiver<()>,
    release: Arc<AtomicBool>,
}

impl SpinGuard {
    /// Waits for the game to enter the stuck step, failing if it never gets there.
    pub fn wait_until_spinning(&self, timeout: Duration) {
        self.started
            .recv_timeout(timeout)
            .expect("the game never reached the stuck step");
    }

    /// Releases the spinning thread now.
    pub fn release(&self) {
        self.release.store(true, Ordering::Release);
    }
}

impl Drop for SpinGuard {
    fn drop(&mut self) {
        self.release();
    }
}

struct SpinFault {
    started: Sender<()>,
    release: Arc<AtomicBool>,
    /// How many human answers must occur before the next step spins.
    after_answers: usize,
}

thread_local! {
    /// Whether the next game this thread starts, or the game playing on this thread, panics
    /// before its stand-in's next decision.
    static PANIC_IN_NEXT_DECISION: Cell<bool> = const { Cell::new(false) };

    /// The saved game whose next replay for a resume on this thread panics.
    static PANIC_ON_REPLAY: RefCell<Option<PathBuf>> = const { RefCell::new(None) };

    static BEFORE_PLAY: Cell<Option<BeforePlay>> = const { Cell::new(None) };

    /// The human's answer, as the choice log records it, that panics each time it is applied
    /// by a game this thread plays or starts.
    static PANIC_ON_ANSWER: RefCell<Option<Entry>> = const { RefCell::new(None) };

    /// If armed, makes the game thread spin in [`before_step`] once `after_answers` reaches 0.
    static SPIN_STEP: RefCell<Option<SpinFault>> = const { RefCell::new(None) };

    /// Card name that panics at the start of any step while on the battlefield.
    static PANIC_ON_BATTLEFIELD_STEP: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Makes every game this thread plays or starts from now on panic each time the human's
/// answer `answer` (its choice log entry) is applied to it, whether the human gives it or a
/// replay of a record holding it does: what an engine bug set off by one answer does. Unlike
/// the other faults, it stays armed, so that a resumed game panics again.
/// [`disarm_panic_on_answer`] disarms it.
pub fn panic_on_answer(answer: Entry) {
    PANIC_ON_ANSWER.set(Some(answer));
}

/// Disarms [`panic_on_answer`] on this thread, for the games it starts from now on.
pub fn disarm_panic_on_answer() {
    PANIC_ON_ANSWER.set(None);
}

/// Makes every game this thread plays or starts from now on panic at the start of a step
/// whenever an object named `name` is on the battlefield. Stays armed until
/// [`disarm_panic_on_battlefield_step`] is called.
pub fn panic_on_battlefield_step(name: &str) {
    PANIC_ON_BATTLEFIELD_STEP.set(Some(name.to_owned()));
}

/// Disarms [`panic_on_battlefield_step`] on this thread, for the games it starts from now on.
pub fn disarm_panic_on_battlefield_step() {
    PANIC_ON_BATTLEFIELD_STEP.set(None);
}

/// Panics if [`panic_on_answer`] armed a panic for `answer` on this thread. The game calls this
/// as it applies each of the human's answers.
pub(crate) fn after_answer(answer: &Entry) {
    let armed = PANIC_ON_ANSWER.with_borrow(|armed| armed.as_ref() == Some(answer));
    assert!(
        !armed,
        "a test fault: a panic applying the answer {answer:?}"
    );
}

/// Makes the next load of the saved game at `path` panic before migration, as a save that
/// sets off an engine bug while migrating would. It panics once on the thread loading it.
pub fn panic_on_replay(path: &Path) {
    PANIC_ON_REPLAY.set(Some(path.to_owned()));
}

/// Panics if [`panic_on_replay`] armed a panic for `path` on this thread, and disarms it. The
/// loader calls this before it migrates a saved game.
pub(crate) fn before_replay(path: &Path) {
    let armed = PANIC_ON_REPLAY.with_borrow(|armed| armed.as_deref() == Some(path));
    if armed {
        PANIC_ON_REPLAY.set(None);
        panic!("a test fault: a panic replaying {}", path.display());
    }
}

/// Makes the next game started from this thread panic on its game thread just before the
/// stand-in agent (the agent that answers the human's decisions for them) decides. It panics
/// once: a game started after that one plays normally.
pub fn panic_in_next_decision() {
    PANIC_IN_NEXT_DECISION.set(true);
}

/// Runs `action` on the next game thread this thread starts, before it publishes any view.
pub fn before_next_game_plays(action: impl FnOnce() + Send + 'static) {
    BEFORE_PLAY.set(Some(Box::new(action)));
}

/// Makes the next game thread started from this thread spin in its step loop as soon as it
/// starts playing, until the returned [`SpinGuard`] is released or dropped.
pub fn spin_on_next_step() -> SpinGuard {
    spin_after(0)
}

/// Makes the next game thread started from this thread spin in its step loop after the human
/// answers their first decision (so the first decision's save is already written), until the
/// returned [`SpinGuard`] is released or dropped.
pub fn spin_after_first_decision() -> SpinGuard {
    spin_after(1)
}

fn spin_after(after_answers: usize) -> SpinGuard {
    let (signal, started) = channel();
    let release = Arc::new(AtomicBool::new(false));
    SPIN_STEP.set(Some(SpinFault {
        release: Arc::clone(&release),
        after_answers,
        started: signal,
    }));
    SpinGuard { started, release }
}

/// The faults armed on this thread, taken off it to carry to a game thread.
pub(crate) struct Armed {
    panic_in_next_decision: bool,
    before_play: Option<BeforePlay>,
    panic_on_answer: Option<Entry>,
    spin_step: Option<SpinFault>,
    panic_on_battlefield_step: Option<String>,
}

impl Armed {
    /// Takes the faults armed on the calling thread, which are no longer armed there, except
    /// [`panic_on_answer`] and [`panic_on_battlefield_step`], which stay armed.
    pub(crate) fn take() -> Armed {
        Armed {
            panic_in_next_decision: PANIC_IN_NEXT_DECISION.take(),
            before_play: BEFORE_PLAY.take(),
            panic_on_answer: PANIC_ON_ANSWER.with_borrow(Clone::clone),
            spin_step: SPIN_STEP.take(),
            panic_on_battlefield_step: PANIC_ON_BATTLEFIELD_STEP.with_borrow(Clone::clone),
        }
    }

    /// Arms the faults on the calling thread: the game thread, as it begins.
    pub(crate) fn arm_here(self) {
        PANIC_IN_NEXT_DECISION.set(self.panic_in_next_decision);
        PANIC_ON_ANSWER.set(self.panic_on_answer);
        SPIN_STEP.set(self.spin_step);
        PANIC_ON_BATTLEFIELD_STEP.set(self.panic_on_battlefield_step);
        if let Some(before_play) = self.before_play {
            before_play();
        }
    }
}

/// Panics if [`panic_in_next_decision`] armed a panic on this thread, and disarms it. The game
/// calls this before its stand-in decides.
pub(crate) fn before_decision() {
    let armed = PANIC_IN_NEXT_DECISION.take();
    assert!(!armed, "a test fault: a panic in the stand-in's decision");
}

/// Notes that the human answered a decision on this game thread, advancing any armed
/// [`spin_after_first_decision`] countdown.
pub(crate) fn note_answer() {
    SPIN_STEP.with_borrow_mut(|slot| {
        if let Some(fault) = slot.as_mut() {
            fault.after_answers = fault.after_answers.saturating_sub(1);
        }
    });
}

/// Spins if a step spin fault is armed and its answer countdown has reached zero, until its
/// [`SpinGuard`] is released or dropped.
pub(crate) fn before_step() {
    let spin = SPIN_STEP.with_borrow_mut(|slot| {
        if slot.as_ref().is_some_and(|fault| fault.after_answers == 0) {
            slot.take()
        } else {
            None
        }
    });
    if let Some(fault) = spin {
        let _ = fault.started.send(());
        while !fault.release.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Panics if [`panic_on_battlefield_step`] armed a card name on this thread and an object with
/// that name is currently on the battlefield.
pub(crate) fn on_step_start<L: vellum_engine::Layout>(
    state: &vellum_engine::State<L>,
    table: &vellum_engine::GameTable,
) {
    PANIC_ON_BATTLEFIELD_STEP.with_borrow(|armed| {
        if let Some(name) = armed.as_deref()
            && state.battlefield().iter().any(|&slot| {
                state
                    .definition_name(table, slot)
                    .eq_ignore_ascii_case(name)
            })
        {
            panic!("a test fault: {name} is on the battlefield at the start of a step");
        }
    });
}
