// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirran Mettle {G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn.
//! Metalcraft — That creature gets +4/+4 until end of turn instead if you control three or more
//! artifacts.
// End of the generated card header.
// Provisional (unread 33e468fe1c2f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirranMettle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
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
    .flavor_words(&[FlavorWord::instead_last(0, "Metalcraft")])
    .card();
