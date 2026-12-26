//! The throw the table shows, and the one its player has already watched.

use vellum_protocol::GameUpdate;
use vellum_protocol::script::{Act, StepTiming};
use vellum_protocol::throw::Release;

use super::Show;
use super::playing::timings_of;
use crate::verbs::throw::{self, Throwing};

impl Show {
    /// The throw the playing script shows at `now`, if its step is under way.
    #[must_use]
    pub fn throw_at(&self, now: u64) -> Option<Throwing<'_>> {
        let playing = self.playing.as_ref()?;
        let compiled = &playing.compiled;
        let script = playing.update.as_ref()?.view.script.as_ref()?;
        let clock = playing.clock(now);
        throw::throws(script, &compiled.laid, compiled.verbs)
            .find(|(_, over)| over.from <= clock && clock < over.to)
            .and_then(|(act, over)| match act {
                Act::Throw {
                    object,
                    mat,
                    release,
                } => Some(Throwing {
                    object,
                    mat,
                    release: *release,
                    over,
                    now: clock,
                }),
                _ => None,
            })
    }

    /// Says how the player released the card they have just watched land on the throw screen, so
    /// that the script that tells that throw does not show it again; none when the session
    /// refused the throw.
    pub fn saw_throw(&mut self, release: Option<Release>) {
        self.seen_throw = release;
    }

    /// The timings of `update`'s script, `timings` or the ones it carries, with no time for the
    /// throw the player has watched.
    pub(super) fn skip_seen_throw(
        &mut self,
        update: &GameUpdate,
        timings: Option<Vec<StepTiming>>,
    ) -> Option<Vec<StepTiming>> {
        let Some(seen) = self.seen_throw else {
            return timings;
        };
        let without = update.view.script.as_ref().and_then(|script| {
            throw::without(script, timings_of(update, timings.as_deref()), seen)
        });
        if without.is_none() {
            return timings;
        }
        self.seen_throw = None;
        without
    }
}
