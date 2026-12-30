// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Taint {1}{U}
//! Enchantment — Aura
//!
//! Enchant enchantment
//! At the beginning of the upkeep of enchanted enchantment's controller, that player loses 2 life
//! unless they pay {2}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerTaint
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&unless(
            &lose_life(that_player(), 2),
            that_player(),
            Cost::mana(mana("{2}")),
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
