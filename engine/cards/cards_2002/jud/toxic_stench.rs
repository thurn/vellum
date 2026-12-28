// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxic Stench {1}{B}
//! Instant
//!
//! Target nonblack creature gets -1/-1 until end of turn.
//! Threshold — If there are seven or more cards in your graveyard, instead destroy that creature.
//! It can't be regenerated.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::ToxicStench
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ])))
        .effect(&if_else(
            THRESHOLD,
            &destroy_without_regeneration(target()),
            &modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::instead_if(0, "Threshold")])
    .card();
