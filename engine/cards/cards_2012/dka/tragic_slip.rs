// Generated from the card store by `just card header`: notes go below the end marker.
//! Tragic Slip {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn.
//! Morbid — That creature gets -13/-13 until end of turn instead if a creature died this turn.
// End of the generated card header.
// Provisional (unread b591bd2fb3a7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TragicSlip
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-13, -13)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::instead_last(0, "Morbid")])
    .card();
