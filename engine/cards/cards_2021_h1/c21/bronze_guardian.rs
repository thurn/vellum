// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronze Guardian {4}{W}
//! Artifact Creature — Golem, */5
//!
//! Double strike
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Other artifacts you control have ward {2}.
//! Bronze Guardian's power is equal to the number of artifacts you control.
// End of the generated card header.
// Provisional (unread de670eed71cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BronzeGuardian
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))))],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
