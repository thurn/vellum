// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Chieftain {3}{G}
//! Creature — Centaur, 3/3
//!
//! Haste
//! Threshold — As long as there are seven or more cards in your graveyard, this creature has "When
//! this creature enters, creatures you control get +1/+1 and gain trample until end of turn."
// End of the generated card header.
// Provisional (unread 736567b5db10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurChieftain
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
