// Generated from the card store by `just card header`: notes go below the end marker.
//! Equinox {W}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Counter target spell if it would destroy a land you control."
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Equinox
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(land())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::WouldDestroy {
                spell: target(),
                objects: permanents(Filter::All(&[land(), yours()])),
            },
            &counter(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EQUINOX: &str = Card::Equinox;
    const STONE_RAIN: &str = Card::StoneRain;
    const LANDS: &[&str] = &[
        Card::Plains,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Forest,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Equinox counters Stone Rain on your land")
            .interaction(&[STONE_RAIN])
            .battlefield(P0, LANDS)
            .hand(P0, &[EQUINOX, STONE_RAIN])
            .actions(&[
                ME.casts(EQUINOX),
                ME.targets(Card::Forest),
                Resolve,
                ME.casts(STONE_RAIN),
                ME.targets(Card::Swamp),
                ME.activates_granted(Card::Forest, 0),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, STONE_RAIN, 1),
                ME.controls(Card::Swamp, 1),
            ]),
        Scenario::new("Equinox doesn't counter Stone Rain on an opponent's land")
            .interaction(&[STONE_RAIN])
            .battlefield(P0, LANDS)
            .hand(P0, &[EQUINOX, STONE_RAIN])
            .battlefield(P1, &[Card::Island])
            .actions(&[
                ME.casts(EQUINOX),
                ME.targets(Card::Forest),
                Resolve,
                ME.casts(STONE_RAIN),
                ME.targets(Card::Island),
                ME.activates_granted(Card::Forest, 0),
                Resolve,
                stack(1),
                Resolve,
                THEM.controls(Card::Island, 0),
            ]),
    ];
}
