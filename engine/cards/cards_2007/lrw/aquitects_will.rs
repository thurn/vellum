// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquitect's Will {U}
//! Kindred Sorcery — Merfolk
//!
//! Put a flood counter on target land. That land is an Island in addition to its other types for as
//! long as it has a flood counter on it. If you control a Merfolk, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AquitectsWill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(land()))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Flood, 1),
            modify(
                target(),
                &[Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(
                    Subtype::Island,
                ))],
                Duration::WhileAffectedHas(CounterKind::Flood),
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Merfolk),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();
