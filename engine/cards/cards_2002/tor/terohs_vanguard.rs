// Generated from the card store by `just card header`: notes go below the end marker.
//! Teroh's Vanguard {3}{W}
//! Creature — Human Nomad, 2/3
//!
//! Flash
//! Threshold — As long as there are seven or more cards in your graveyard, this creature has "When
//! this creature enters, creatures you control gain protection from black until end of turn."
// End of the generated card header.
// Provisional (unread aaa062aa9b4d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerohsVanguard
    .keywords(Keywords::FLASH)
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
        &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
        Duration::EndOfTurn,
    ))])
    .card();
