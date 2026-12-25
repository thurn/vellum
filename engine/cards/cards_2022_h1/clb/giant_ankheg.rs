// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Ankheg {6}{G}{G}
//! Creature — Insect, 8/8
//!
//! Trample
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Other creatures you control have trample and ward {2}.
// End of the generated card header.
// Provisional (unread 57203769dc24, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantAnkheg
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
