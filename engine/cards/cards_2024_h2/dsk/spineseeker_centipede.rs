// Generated from the card store by `just card header`: notes go below the end marker.
//! Spineseeker Centipede {2}{G}
//! Creature — Insect, 2/1
//!
//! When this creature enters, search your library for a basic land card, reveal it, put it into
//! your hand, then shuffle.
//! Delirium — This creature gets +1/+2 and has vigilance as long as there are four or more card
//! types among cards in your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::SpineseekerCentipede
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(DELIRIUM),
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
