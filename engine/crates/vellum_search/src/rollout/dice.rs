//! What a rollout answers about dice that have just been rolled.

use vellum_engine::card::Purpose;
use vellum_engine::{Choice, Decision, Layout, Opt, Seat};

use super::Pick;
use crate::bounded::Quantity as _;

/// Whether `purpose` asks which roll to ignore or whether to change one.
pub(super) fn asks(purpose: Purpose) -> bool {
    matches!(
        purpose,
        Purpose::IgnoreDie | Purpose::DieModifier | Purpose::AdjustDie
    )
}

/// Whether the higher or the lower number is better depends on the card that rolls. High rolls are
/// better on nearly every one, so the player `me` ignores their own lowest and an opponent's
/// highest, and pays for no change, which is the first option of both other questions.
pub(super) fn decide<L: Layout>(d: &Decision<L>, me: Seat, pick: &mut Pick<'_, '_>) -> Choice {
    if d.prompt.purpose != Purpose::IgnoreDie {
        return pick.fixed(d, Choice(0));
    }
    let own = d.prompt.die_roller() == Some(me);
    pick.choose_fixed(d, |c| match c.option() {
        Some(Opt::Number(n)) if own => Some(-n.quantity()),
        Some(Opt::Number(n)) => Some(n.quantity()),
        _ => None,
    })
}
