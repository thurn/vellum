// Generated from the card store by `just card header`: notes go below the end marker.
//! Constricting Sliver {5}{W}
//! Creature — Sliver, 3/3
//!
//! Sliver creatures you control have "When this creature enters, you may exile target creature an
//! opponent controls until this creature leaves the battlefield."
// End of the generated card header.
// Phase draft 6bd7201b095a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConstrictingSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&may(you(), &exile_until_this_leaves(target())))])
    .card();
