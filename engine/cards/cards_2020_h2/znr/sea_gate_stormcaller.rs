// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Gate Stormcaller {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! Kicker {4}{U}
//! When this creature enters, copy the next instant or sorcery spell with mana value 2 or less you
//! cast this turn when you cast it. If this creature was kicked, copy that spell twice instead. You
//! may choose new targets for the copies.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NEXT_SPELL: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[instant_or_sorcery(), mana_value_at_most(2)]),
)
.next_this_turn();

pub static CARD: CardDef = Printed::SeaGateStormcaller
    .abilities(&[
        when_enters(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &delay(2),
            &delay(1),
        )),
        Ability::triggered(&NEXT_SPELL).effect(&copy_spell(Objects::TriggeredOn)),
        Ability::triggered(&NEXT_SPELL)
            .effect(&copy_spell_times(Objects::TriggeredOn, Amount::Fixed(2))),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
