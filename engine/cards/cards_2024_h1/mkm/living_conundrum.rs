// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Conundrum {4}{U}
//! Creature — Elemental, 2/5
//!
//! Hexproof
//! If you would draw a card while your library has no cards in it, skip that draw instead.
//! As long as there are no cards in your library, this creature has base power and toughness 10/10
//! and has flying and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LIBRARY_IS_EMPTY: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Library,
        filter: yours(),
    }),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::LivingConundrum
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::You))
            .only_if(&LIBRARY_IS_EMPTY)
            .effect(&sequence(&[])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(LIBRARY_IS_EMPTY),
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(10), &Amount::Fixed(10)),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
            ],
        }),
    ])
    .card();
