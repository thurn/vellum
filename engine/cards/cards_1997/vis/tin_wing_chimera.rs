// Generated from the card store by `just card header`: notes go below the end marker.
//! Tin-Wing Chimera {4}
//! Artifact Creature — Chimera, 2/2
//!
//! Flying
//! Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It gains flying. (This
//! effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 3d76f9d680ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TinWingChimera
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Chimera),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusTwoPlusTwo, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::Indefinite,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
