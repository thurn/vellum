//! The rollout policy's answer to the untap step's question
//! ([`vellum_engine::card::Purpose::KeepTapped`]): which of the seat's tapped permanents with
//! "You may choose not to untap this artifact during your untap step" stay tapped. Option 0,
//! the end, would untap them all, which ends every lock they hold ("for as long as this
//! artifact remains tapped"). Reads only the seat's own permanents and the effects they
//! hold, which every player sees.

use vellum_engine::decision::Decision;
use vellum_engine::observation::Observation;
use vellum_engine::{Choice, Layout, Seat};

use crate::rollout::Pick;

/// Keeps tapped exactly the candidates that hold an effect lasting while they stay tapped, and
/// untaps the rest: a kept one scores above the end, and any other below it. Its scores are
/// fixed, even in a softmax rollout, so a source never untaps by chance and frees what it
/// locks.
pub(in crate::rollout) fn keep_tapped<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    me: Seat,
    pick: &mut Pick<'_, '_>,
) -> Choice {
    pick.choose_fixed(d, |c| match c.object() {
        Some(slot) => Some(
            if obs.controller(slot) == me && obs.shown().holds_tapped_bound(slot) {
                1
            } else {
                -1
            },
        ),
        None => Some(0),
    })
}
