// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Meltdown {1}{U}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature or Vehicle
//! When this Aura enters, you get {E}{E} (two energy counters).
//! Enchanted creature gets -4/-0.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherMeltdown
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Vehicle),
        ]))),
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Types(Types::CREATURE),
            )),
            modifications: &[Modification::ModifyPt(-4, 0)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // It stays on an uncrewed Vehicle and shrinks it once it is a creature.
        Scenario::new("Aether Meltdown on a Vehicle that is crewed later")
            .interaction(&[Card::LlanowarElves, Card::SmugglersCopter])
            .hand(P0, &[Card::AetherMeltdown])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::LlanowarElves,
                    Card::SmugglersCopter,
                ],
            )
            .actions(&[
                ME.casts(Card::AetherMeltdown),
                ME.targets(Card::SmugglersCopter),
                Resolve,
                Resolve,
                ME.controls(Card::AetherMeltdown, 1),
                ME.player_counters(CounterKind::Energy, 2),
                ME.activates(Card::SmugglersCopter, 2),
                Resolve,
                ME.pt(Card::SmugglersCopter, -1, 3),
            ]),
    ];
}
