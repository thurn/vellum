// Generated from the card store by `just card header`: notes go below the end marker.
//! For the Family {G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If you control four or more creatures, that
//! creature gets +4/+4 until end of turn instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForTheFamily
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
