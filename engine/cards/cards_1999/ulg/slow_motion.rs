// Generated from the card store by `just card header`: notes go below the end marker.
//! Slow Motion {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the upkeep of enchanted creature's controller, that player sacrifices that
//! creature unless they pay {2}.
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlowMotion
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&unless(
            // Named through a filter, so that the enchanted creature's controller, and not
            // the Aura's, sacrifices it, and only while "that player" controls it (CR 701.21a).
            &if_then(
                Condition::WasControlledBy(Objects::AttachedTo, &Players::ThatPlayer),
                &sacrifice(matching(&Objects::AttachedTo, Filter::Any)),
            ),
            that_player(),
            Cost::mana(mana("{2}")),
        )),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
