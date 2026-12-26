// Generated from the card store by `just card header`: notes go below the end marker.
//! Wave of Terror {2}{B}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of your draw step, destroy each creature with mana value equal to the number of
//! age counters on this enchantment. They can't be regenerated.
// End of the generated card header.
// Provisional (unread e147f3122db6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaveOfTerror
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(
            &destroy_without_regeneration(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::Equal,
                    StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Age)),
                ),
            ]))),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
