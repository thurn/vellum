// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron-Heart Chimera {4}
//! Artifact Creature — Chimera, 2/2
//!
//! Vigilance
//! Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It gains vigilance.
//! (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 7654da2a167b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronHeartChimera
    .keywords(Keywords::VIGILANCE)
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
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::Indefinite,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
