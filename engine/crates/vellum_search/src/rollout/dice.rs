//! What a rollout answers about dice that have just been rolled.

use vellum_engine::card::Purpose;
use vellum_engine::{Choice, Decision, Layout, Observation, Opt, Seat, UnsignedNumber as _};

use super::Pick;
use crate::bounded::Quantity as _;

/// Whether `purpose` asks which roll to ignore, or whether to pay to change one or roll it again.
pub(super) fn asks(purpose: Purpose) -> bool {
    matches!(
        purpose,
        Purpose::IgnoreDie
            | Purpose::DieModifier
            | Purpose::AdjustDie
            | Purpose::RerollDice
            | Purpose::RerollStoredDice
            | Purpose::ExchangeDie
            | Purpose::ExchangeBaseStat
    )
}

/// Whether the higher or the lower number is better depends on the card that rolls. High rolls are
/// better on nearly every one, so the player `me` ignores their own lowest and an opponent's
/// highest, and neither pays for anything nor changes a result, which is the first option of the
/// other questions. Which number to exchange is asked only after a die is chosen, and takes the
/// first too.
///
/// Of the results stored on a permanent, the player rerolls each one outside the largest group of
/// equal results, since a reroll costs nothing and matching results are what the group counts.
pub(super) fn decide<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    me: Seat,
    pick: &mut Pick<'_, '_>,
) -> Choice {
    if d.prompt.purpose == Purpose::RerollStoredDice {
        let stored = d
            .about
            .min(|slot| slot)
            .map_or_else(Vec::new, |slot| obs.shown().stored_dice(slot));
        let alike = |value: i64| stored.iter().filter(|&&(_, other)| other == value).count();
        let kept =
            (stored.iter().map(|&(_, value)| value)).max_by_key(|&value| (alike(value), value));
        let next = d.candidates.options().position(|option| match option {
            Opt::Number(place) => stored
                .get(place.to_usize())
                .is_some_and(|&(_, value)| Some(value) != kept),
            _ => false,
        });
        return pick.fixed(d, Choice::at(next.unwrap_or(0)));
    }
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
