// Generated from the card store by `just card header`: notes go below the end marker.
//! Reptil, Dinomorpher {G}
//! Legendary Creature — Human Hero, 1/2
//!
//! Brontosaurus — {3}: Until end of turn, Reptil becomes a Dinosaur Hero with base power and
//! toughness 3/5 and gains reach and vigilance.
//! Tyrannosaurus Rex — {6}: Until end of turn, Reptil becomes a Dinosaur Hero with base power and
//! toughness 6/6 and gains trample.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReptilDinomorpher
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[
                Modification::SetSubtype(Subtype::Dinosaur),
                Modification::AddSubtype(Subtype::Hero),
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(5)),
                Modification::AddKeywords(Keywords::REACH.union(Keywords::VIGILANCE)),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{6}"))).effect(&modify(
            this(),
            &[
                Modification::SetSubtype(Subtype::Dinosaur),
                Modification::AddSubtype(Subtype::Hero),
                Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Brontosaurus"),
        FlavorWord::new(1, "Tyrannosaurus Rex"),
    ])
    .card();
