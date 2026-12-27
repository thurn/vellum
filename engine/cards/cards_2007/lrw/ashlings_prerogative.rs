// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashling's Prerogative {1}{R}
//! Enchantment
//!
//! As this enchantment enters, choose odd or even. (Zero is even.)
//! Each creature with mana value of the chosen quality has haste.
//! Each creature without mana value of the chosen quality enters tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshlingsPrerogative
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Parity)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::Chosen(ChosenKind::Parity),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
            creature(),
            Filter::Not(&Filter::Chosen(ChosenKind::Parity)),
        ]))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PREROGATIVE: &str = Card::AshlingsPrerogative;
    const ISLAND: &str = Card::Island;
    const MOUNTAIN: &str = Card::Mountain;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "with even chosen, mana value 2 or 0 has haste and mana value 3 enters tapped",
        )
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS],
        )
        .hand(
            P0,
            &[
                PREROGATIVE,
                Prop::Vanilla,
                Prop::Flier,
                Prop::ColorlessCreature,
            ],
        )
        .actions(&[
            ME.casts(PREROGATIVE),
            Resolve,
            ME.chooses_named("Even"),
            ME.casts(Prop::Vanilla),
            Resolve,
            ME.tapped(Prop::Vanilla, 0),
            ME.casts(Prop::ColorlessCreature),
            Resolve,
            ME.tapped(Prop::ColorlessCreature, 0),
            ME.casts(Prop::Flier),
            Resolve,
            ME.tapped(Prop::Flier, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            ME.attacks_with(Prop::ColorlessCreature),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
        Scenario::new("with odd chosen, mana value 3 has haste and mana value 2 enters tapped")
            .battlefield(
                P0,
                &[MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS],
            )
            .hand(P0, &[PREROGATIVE, Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.casts(PREROGATIVE),
                Resolve,
                ME.chooses_named("Odd"),
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.tapped(Prop::Vanilla, 1),
                ME.casts(Prop::Flier),
                Resolve,
                ME.tapped(Prop::Flier, 0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Flier),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];
}
