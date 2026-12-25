// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomb Hex {2}{B}
//! Instant
//!
//! Target creature gets -2/-2 until end of turn.
//! Landfall — If you had a land enter the battlefield under your control this turn, that creature
//! gets -4/-4 until end of turn instead.
// End of the generated card header.
// Provisional (unread 9e11ac6a9a6b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TombHex
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::instead_if(0, "Landfall")])
    .card();
