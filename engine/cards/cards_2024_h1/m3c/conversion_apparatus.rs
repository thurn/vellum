// Generated from the card store by `just card header`: notes go below the end marker.
//! Conversion Apparatus {3}
//! Artifact
//!
//! {T}: Add {C}.
//! {3}, {T}: You get {E}{E}{E} (three energy counters).
//! {T}, Pay {E}{E}{E}: Add three mana in any combination of colors.
// End of the generated card header.
// Provisional (unread f151de2b561c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ConversionApparatus
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
                .effect(&add_player_counters(you(), CounterKind::Energy, 3)),
            Ability::mana_of(
                Cost::of_parts(&[CostPart::TAP, CostPart::PayCounters(CounterKind::Energy, 3)]),
                &[Term::each_of(
                    (1 << ManaColor::White.index())
                        | (1 << ManaColor::Blue.index())
                        | (1 << ManaColor::Black.index())
                        | (1 << ManaColor::Red.index())
                        | (1 << ManaColor::Green.index()),
                    3,
                )],
            ),
        ])
        .card();
