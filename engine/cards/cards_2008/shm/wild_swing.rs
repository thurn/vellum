// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Swing {3}{R}
//! Sorcery
//!
//! Choose three target nonenchantment permanents. Destroy one of them at random.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildSwing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            3,
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::ENCHANTMENT)),
        ))
        .effect(&sequence(&[
            choose_at_random(target()),
            destroy(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The three targets are alike, so every random choice ends in the same position.
        Scenario::new("Wild Swing destroys exactly one of its three targets")
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[Card::WildSwing])
            .battlefield(P1, &[Prop::Vanilla; 3])
            .actions(&[
                ME.casts(Card::WildSwing),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Battlefield, Prop::Vanilla, 2),
            ]),
    ];
}
