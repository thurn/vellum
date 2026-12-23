// Generated from the card store by `just card header`: notes go below the end marker.
//! Stegron the Dinosaur Man {4}{R}
//! Legendary Creature — Dinosaur Villain, 5/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Dinosaur Formula — {1}{R}, Discard this card: Until end of turn, target creature you control
//! gets +3/+1 and becomes a Dinosaur in addition to its other types.
// End of the generated card header.
// Provisional (oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StegronTheDinosaurMan
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 1),
                    Modification::AddSubtype(Subtype::Dinosaur),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Dinosaur Formula")])
    .card();
