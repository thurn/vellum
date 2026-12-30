// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Bestiary {W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, sacrifice this Aura unless you pay {W}{W}.
//! Enchanted creature can't attack or block, and its activated abilities with {T} in their costs
//! can't be activated.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::SerraBestiary
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{W}{W}"))),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::AttackOrBlock(Objects::AttachedTo),
                when: When::Never,
            }),
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::ActivateTapAbilities(AbilitySources::AttachedTo),
                when: When::Never,
            })
            .in_paragraph_before(),
        ])
        .wordings(&[Wording::of(3).refers(&[(1, Reference::It)])])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BESTIARY: &str = Card::SerraBestiary;
    const TIM: &str = Card::ProdigalSorcerer;
    const ELVES: &str = Card::LlanowarElves;
    const FIREBREATHER: &str = Card::ShivanDragon;

    const WHITE: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Plains, Card::Plains])
        .hand(P0, &[BESTIARY])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        WHITE
            .titled("its ability with {T} in its cost can't be activated")
            .interaction(&[TIM])
            .battlefield(P1, &[TIM])
            .actions(&[
                ME.casts(BESTIARY),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.can_activate(TIM, false),
            ]),
        // Nothing else could make {G}, so the Bears can't be cast.
        WHITE
            .titled("its mana ability with {T} in its cost can't be activated")
            .interaction(&[ELVES])
            .battlefield(P1, &[ELVES, Card::Island])
            .hand(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(BESTIARY),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                // To pass, or to play the Island drawn.
                THEM.deciding(DecisionKind::Priority, 2),
            ]),
        WHITE
            .titled("its ability without {T} in its cost can be activated")
            .interaction(&[FIREBREATHER])
            .battlefield(P1, &[FIREBREATHER, Card::Mountain])
            .actions(&[
                ME.casts(BESTIARY),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.can_activate(FIREBREATHER, true),
            ]),
    ];
}
