// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertai's Familiar {1}{U}
//! Creature — Illusion, 2/2
//!
//! Phasing (This phases in or out before you untap during each of your untap steps. While it's
//! phased out, it's treated as though it doesn't exist.)
//! When this creature phases out or leaves the battlefield, mill three cards.
//! {U}: Until your next upkeep, this creature can't phase out.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "When this creature phases out or leaves the battlefield": one ability that either event triggers.
const PHASES_OUT_OR_LEAVES: Trigger = Trigger::PHASES_OUT.also(&Trigger::LEAVES);

pub static CARD: CardDef = Printed::ErtaisFamiliar
    .keywords(Keywords::PHASING)
    .abilities(&[
        Ability::triggered(&PHASES_OUT_OR_LEAVES).effect(&mill(you(), 3)),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::ChangeRule {
            rule: &RuleChange {
                players: Players::You,
                what: Governed::CantPhaseOut(Objects::This),
                when: When::Never,
            },
            duration: Duration::UntilYourNextUpkeep,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAMILIAR: &str = Card::ErtaisFamiliar;
    const RIPPLE: &str = Card::RealityRipple;
    const ISLAND: &str = Card::Island;

    // XMage has a creature that starts on the battlefield phase out before the first main phase, so
    // the scenarios that need it there on their first turn cast it.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("phasing out in its controller's untap step mills three cards")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[FAMILIAR])
            .library(P0, &[ISLAND; 6])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                ME.controls(FAMILIAR, 0),
                stack(1),
                Resolve,
                ME.has_cards(Zone::Graveyard, 3),
                // It phases in two turns later, which triggers nothing.
                advance_to(5, TurnStep::Upkeep),
                ME.controls(FAMILIAR, 1),
                stack(0),
                ME.has_cards(Zone::Graveyard, 3),
            ]),
        Scenario::new("the ability holds it through one untap step and not the next")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[ISLAND; 3])
            .hand(P0, &[FAMILIAR])
            .library(P0, &[ISLAND; 8])
            .library(P1, &[ISLAND; 9])
            .actions(&[
                ME.casts(FAMILIAR),
                Resolve,
                ME.activates(FAMILIAR, 1),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.controls(FAMILIAR, 1),
                stack(0),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(5, TurnStep::Upkeep),
                ME.controls(FAMILIAR, 0),
                stack(1),
                Resolve,
                ME.has_cards(Zone::Graveyard, 3),
            ]),
        Scenario::new("while the ability lasts an effect can't phase it out either")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[ISLAND; 5])
            .interaction(&[RIPPLE])
            .hand(P0, &[FAMILIAR, RIPPLE])
            .library(P0, &[ISLAND; 9])
            .actions(&[
                ME.casts(FAMILIAR),
                Resolve,
                ME.activates(FAMILIAR, 1),
                Resolve,
                ME.casts(RIPPLE),
                ME.targets(FAMILIAR),
                Resolve,
                ME.controls(FAMILIAR, 1),
                stack(0),
                ME.has_cards(Zone::Graveyard, 1),
            ]),
        Scenario::new("an effect that phases it out mills three cards")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[ISLAND; 4])
            .interaction(&[RIPPLE])
            .hand(P0, &[FAMILIAR, RIPPLE])
            .library(P0, &[ISLAND; 9])
            .actions(&[
                ME.casts(FAMILIAR),
                Resolve,
                ME.casts(RIPPLE),
                ME.targets(FAMILIAR),
                Resolve,
                ME.controls(FAMILIAR, 0),
                Resolve,
                ME.has_cards(Zone::Graveyard, 4),
            ]),
        Scenario::new("leaving the battlefield mills three cards")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[FAMILIAR])
            .battlefield(P1, &[ISLAND; 3])
            .hand(P1, &[Prop::Removal])
            .library(P0, &[ISLAND; 6])
            .actions(&[
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, FAMILIAR, 1),
                Resolve,
                ME.has_cards(Zone::Graveyard, 3),
            ]),
        Scenario::new("Ertai's Familiar ignores Slip Out the Back's phasing")
            .interaction(&[Card::SlipOutTheBack])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Card::ErtaisFamiliar, Card::SlipOutTheBack])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::ErtaisFamiliar),
                Action::pass(P0),
                Action::activate(P0, Card::ErtaisFamiliar, 1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::SlipOutTheBack),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ErtaisFamiliar,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::ErtaisFamiliar,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
            ]),
        Scenario::new("A blinked Ertai's Familiar loses its ban on phasing out")
            .interaction(&[Card::Blur])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::ErtaisFamiliar, Card::Blur])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::ErtaisFamiliar),
                Action::pass(P0),
                Action::activate(P0, Card::ErtaisFamiliar, 1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Blur),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 7,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ErtaisFamiliar,
                    count: 0,
                }),
            ]),
    ];
}
