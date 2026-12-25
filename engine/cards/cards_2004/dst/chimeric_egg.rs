// Generated from the card store by `just card header`: notes go below the end marker.
//! Chimeric Egg {3}
//! Artifact
//!
//! Whenever an opponent casts a nonartifact spell, put a charge counter on this artifact.
//! Remove three charge counters from this artifact: This artifact becomes a 6/6 Construct artifact
//! creature with trample until end of turn.
// End of the generated card header.
// Provisional (unread 7912be82e68e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChimericEgg
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::casts(
                    Players::EachOpponent,
                    Filter::Not(&Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::Charge,
            3,
        )]))
        .effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Construct),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
