// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Etchings {B}{B}{B}
//! Enchantment
//!
//! Cumulative upkeep {B} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of your end step, draw a card for each age counter on this enchantment.
//! When this enchantment is put into a graveyard from the battlefield, you lose 2 life for each age
//! counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianEtchings
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{B}"))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::Age),
        }),
        Ability::triggered(&Trigger::DIES).effect(&Effect::LoseLife {
            player: you(),
            amount: Amount::Times(2, &Amount::Counters(Objects::This, CounterKind::Age)),
        }),
    ])
    .wordings(&[Wording::of(2).says_you().refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
