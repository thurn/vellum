// Generated from the card store by `just card header`: notes go below the end marker.
//! Kira, Great Glass-Spinner {1}{U}{U}
//! Legendary Creature — Spirit, 2/2
//!
//! Flying
//! Creatures you control have "Whenever this creature becomes the target of a spell or ability for
//! the first time each turn, counter that spell or ability."
// End of the generated card header.
// Provisional (unread 14382339b527, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiraGreatGlassSpinner
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)
            .first_time_each_turn()
            .effect(&counter(that_card())),
    ])
    .card();
