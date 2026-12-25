// Generated from the card store by `just card header`: notes go below the end marker.
//! Nervous Gardener {1}{G}
//! Creature — Dryad, 2/2
//!
//! Disguise {G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it
//! face up any time for its disguise cost.)
//! When this creature is turned face up, search your library for a land card with a basic land
//! type, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NervousGardener
    .abilities(
        &[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Subtype(Subtype::Island),
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Subtype(Subtype::Forest),
                ]),
            ]),
            Found::RevealToHand,
        ))],
    )
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{G}")))])
    .card();
