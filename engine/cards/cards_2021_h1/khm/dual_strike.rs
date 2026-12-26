// Generated from the card store by `just card header`: notes go below the end marker.
//! Dual Strike {R}{R}
//! Instant
//!
//! When you next cast an instant or sorcery spell with mana value 4 or less this turn, copy that
//! spell. You may choose new targets for the copy.
//! Foretell {R} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL_INSTANT_OR_SORCERY: Filter = Filter::All(&[
    instant_or_sorcery(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Fixed(4)),
    ),
]);

pub static CARD: CardDef = Printed::DualStrike
    .abilities(&[
        Ability::spell().effect(&delay(1)),
        Ability::triggered(
            &Trigger::casts(Players::You, SMALL_INSTANT_OR_SORCERY).next_this_turn(),
        )
        .effect(&copy_spell(Objects::TriggeredOn)),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{R}"))])
    .card();
