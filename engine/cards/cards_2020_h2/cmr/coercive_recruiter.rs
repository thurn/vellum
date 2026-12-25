// Generated from the card store by `just card header`: notes go below the end marker.
//! Coercive Recruiter {4}{R}
//! Creature — Orc Pirate, 4/3
//!
//! Whenever this creature or another Pirate you control enters, gain control of target creature
//! until end of turn. Untap that creature. Until end of turn, it gains haste and becomes a Pirate
//! in addition to its other types.
// End of the generated card header.
// Provisional (unread 19d141a6b83b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Pirate),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CoerciveRecruiter
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddSubtype(Subtype::Pirate),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
