//! Faults that tests make happen once, to check how the session recovers from them. Only tests
//! call this module. It is public, not behind `#[cfg(test)]`, because the tests under `tests/`
//! and the client's tests call it, and neither can see a `pub(crate)` item.
//!
//! A fault is armed on the calling thread and carried to the game thread of the next game that
//! thread starts, so tests running in parallel in one process never set off each other's faults.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

use crate::replay::Entry;

type BeforePlay = Box<dyn FnOnce() + Send>;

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

/// The faults armed on this thread, taken off it to carry to a game thread.
pub(crate) struct Armed {
    panic_in_next_decision: bool,
    before_play: Option<BeforePlay>,
    panic_on_answer: Option<Entry>,
}

impl Armed {
    /// Takes the faults armed on the calling thread, which are no longer armed there, except
    /// [`panic_on_answer`], which stays armed.
    pub(crate) fn take() -> Armed {
        Armed {
            panic_in_next_decision: PANIC_IN_NEXT_DECISION.take(),
            before_play: BEFORE_PLAY.take(),
            panic_on_answer: PANIC_ON_ANSWER.with_borrow(Clone::clone),
        }
    }

    /// Arms the faults on the calling thread: the game thread, as it begins.
    pub(crate) fn arm_here(self) {
        PANIC_IN_NEXT_DECISION.set(self.panic_in_next_decision);
        PANIC_ON_ANSWER.set(self.panic_on_answer);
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
