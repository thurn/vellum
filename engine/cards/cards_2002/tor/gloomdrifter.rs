// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloomdrifter {3}{B}
//! Creature — Zombie Minion, 2/2
//!
//! Flying
//! Threshold — As long as there are seven or more cards in your graveyard, this creature has "When
//! this creature enters, nonblack creatures get -2/-2 until end of turn."
// End of the generated card header.
// Provisional (unread 36c088bd2f60, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gloomdrifter
    .keywords(Keywords::FLYING)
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
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ])),
        &[Modification::ModifyPt(-2, -2)],
        Duration::EndOfTurn,
    ))])
    .card();
