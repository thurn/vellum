// Generated from the card store by `just card header`: notes go below the end marker.
//! One, Borg Evolved {4}{W}{U}{B}
//! Legendary Artifact Creature — Borg Artificer, 3/3
//!
//! Artifact creatures you control have flying, double strike, vigilance, menace, lifelink, and ward
//! {2}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneBorgEvolved
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::DOUBLE_STRIKE)
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::MENACE)
                    .union(Keywords::LIFELINK),
            ),
            Modification::grant(0),
        ],
    })])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
