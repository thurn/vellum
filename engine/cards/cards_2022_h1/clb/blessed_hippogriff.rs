// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Hippogriff {3}{W}
//! Creature — Hippogriff, 2/3
//!
//! Flying
//! Whenever this creature attacks, target attacking creature without flying gains flying until end
//! of turn.
//!
//! Tyr's Blessing {W}
//! Instant — Adventure
//!
//! Target creature gains indestructible until end of turn. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Phase draft 4c688c8ccf37: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BlessedHippogriff,
    PrintedShape::BlessedHippogriff,
    &[
        Printed::BlessedHippogriff
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::ATTACKS)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    ]),
                ))
                .effect(&modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ))]),
        Printed::TyrsBlessing.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ))]),
    ],
);
