// Generated from the card store by `just card header`: notes go below the end marker.
//! Withercrown {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has base power 0 and has "At the beginning of your upkeep, you lose 1 life
//! unless you sacrifice this creature."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// An "unless" cost can't sacrifice the ability's own source, so "unless you sacrifice this
/// creature" is an optional sacrifice and then the loss if it wasn't made.
pub static CARD: CardDef = Printed::Withercrown
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePower(&Amount::Fixed(0)),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Not(&Condition::Did), &lose_life(you(), 1)),
        ])),
    ])
    .card();
