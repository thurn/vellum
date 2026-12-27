// Generated from the card store by `just card header`: notes go below the end marker.
//! Break of Day {1}{W}
//! Instant
//!
//! Creatures you control get +1/+1 until end of turn.
//! Fateful hour — If you have 5 or less life, those creatures gain indestructible until end of
//! turn. (Damage and effects that say "destroy" don't destroy them.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::BreakOfDay
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(YOURS, &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        if_then(
            Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtMost,
                Amount::Fixed(5),
            ),
            &modify(
                YOURS,
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::last(0, "Fateful hour")])
    .card();
