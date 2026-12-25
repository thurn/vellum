// Generated from the card store by `just card header`: notes go below the end marker.
//! Built to Smash {R}
//! Instant
//!
//! Target attacking creature gets +3/+3 until end of turn. If it's an artifact creature, it gains
//! trample until end of turn.
// End of the generated card header.
// Provisional (unread 11e78326742c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BuiltToSmash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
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
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
