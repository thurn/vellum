//! The rollout policy's answers to the questions a permanent asks as it enters, or as an
//! entering creature's trigger resolves: riot's and unleash's additional counter, and graft's
//! move. Each reads only what every player sees.

use vellum_engine::card::{Rewrite, Types};
use vellum_engine::decision::Decision;
use vellum_engine::observation::Observation;
use vellum_engine::table::GameTable;
use vellum_engine::{Layout, Seat, TurnStep};

/// Whether `me` takes the additional counter the entering permanent `d` is about offers
/// ([`vellum_engine::card::Purpose::EntryCounter`]). The counter is taken, except that riot's
/// haste is taken instead for a creature entering in `me`'s first main phase while no creature
/// of an opponent's is untapped to block it, so that it attacks this turn.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the abilities printed on the face of the entering permanent"
)]
pub(in crate::rollout) fn take_counter<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    me: Seat,
) -> bool {
    let Some(slot) = d.about.sole() else {
        return true;
    };
    let Some(card) = obs.card(slot) else {
        return true;
    };
    let face = t.def(card).face(obs.object(slot).face());
    let hasty = face.abilities.iter().any(|a| {
        a.replacement().is_some_and(|r| {
            matches!(r.rewrite, Rewrite::MayAddCounter { otherwise, .. } if !otherwise.is_empty())
        })
    });
    let turn = obs.turn();
    let attacks_now = hasty
        && face.types.contains(Types::CREATURE)
        && turn.active() == me
        && turn.step() == TurnStep::PrecombatMain;
    !attacks_now || blockers_untapped(obs, me)
}

/// Whether an opponent of `me` controls an untapped creature.
fn blockers_untapped<L: Layout>(obs: Observation<'_, L>, me: Seat) -> bool {
    obs.battlefield().iter().any(|&slot| {
        obs.controller(slot) != me
            && !obs.object(slot).is_tapped()
            && obs.derived(slot).types.contains(Types::CREATURE)
    })
}

/// Whether `me` moves a counter onto the permanent `d` is about
/// ([`vellum_engine::card::Purpose::Graft`]): only onto a permanent `me` controls.
pub(in crate::rollout) fn graft<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    me: Seat,
) -> bool {
    d.about
        .sole()
        .is_some_and(|slot| obs.controller(slot) == me)
}
