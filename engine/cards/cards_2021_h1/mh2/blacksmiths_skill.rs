// Generated from the card store by `just card header`: notes go below the end marker.
//! Blacksmith's Skill {W}
//! Instant
//!
//! Target permanent gains hexproof and indestructible until end of turn. If it's an artifact
//! creature, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread fecace1ad02c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BlacksmithsSkill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
