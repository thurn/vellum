// Generated from the card store by `just card header`: notes go below the end marker.
//! Tragic Fall {1}{B}
//! Instant
//!
//! Target creature gets -3/-3 until end of turn.
//! Hellbent — That creature gets -13/-13 until end of turn instead if you have no cards in hand.
// End of the generated card header.
// Provisional (unread 6f7676e98fb6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TragicFall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-13, -13)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::instead_last(0, "Hellbent")])
    .card();
