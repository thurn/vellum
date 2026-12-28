// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Resonance {2}{G}{G}
//! Enchantment — Aura
//!
//! Enchant permanent
//! At the beginning of your first main phase, add mana equal to enchanted permanent's mana cost.
//! (Mana cost includes color. If a mana symbol has multiple colors, choose one.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElementalResonance
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &Effect::Choice(ChoiceEffect::AddManaCostOf(Objects::AttachedTo)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESONANCE: &str = Card::ElementalResonance;
    const FORESTS: &[&str] = &[Card::Forest, Card::Forest, Card::Forest, Card::Forest];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Elemental Resonance adds a half of each hybrid symbol, chosen apart")
            .interaction(&[Card::BorosGuildmage])
            .hand(P0, &[RESONANCE])
            .battlefield(P0, FORESTS)
            .battlefield(P1, &[Card::BorosGuildmage])
            .actions(&[
                ME.casts(RESONANCE),
                ME.targets(Card::BorosGuildmage),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.chooses_color(Colors::WHITE),
                ME.mana(ManaColor::Red, 1),
                ME.mana(ManaColor::White, 1),
            ]),
        // Its cost is {2/W}{2/U}{2/B}{2/R}{2/G}. The generic half of a symbol is two colorless mana.
        Scenario::new(
            "Elemental Resonance adds two colorless mana for the generic half of a symbol",
        )
        .interaction(&[Card::ReaperKing])
        .hand(P0, &[RESONANCE])
        .battlefield(P0, FORESTS)
        .battlefield(P1, &[Card::ReaperKing])
        .actions(&[
            ME.casts(RESONANCE),
            ME.targets(Card::ReaperKing),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.chooses_color(Colors::WHITE),
            ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 5 }),
            ME.chooses_color(Colors::BLACK),
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::GREEN),
            ME.mana(ManaColor::White, 1),
            ME.mana(ManaColor::Blue, 0),
            ME.mana(ManaColor::Colorless, 2),
        ]),
    ];
}
