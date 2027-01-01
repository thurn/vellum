// Generated from the card store by `just card header`: notes go below the end marker.
//! Hope of Ghirapur {1}
//! Legendary Artifact Creature — Thopter, 1/1
//!
//! Flying
//! Sacrifice Hope of Ghirapur: Until your next turn, target player who was dealt combat damage by
//! Hope of Ghirapur this turn can't cast noncreature spells.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HopeOfGhirapur
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::player_damaged_by_this())
        .effect(&change_rule(
            &RuleChange {
                players: target_player(),
                what: Governed::CastSpells(Filter::Not(&Filter::Types(Types::CREATURE))),
                when: When::Never,
            },
            Duration::UntilYourNextTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOPE: &str = Card::HopeOfGhirapur;
    const BLINK: &str = Card::MomentaryBlink;
    const ANGER: &str = Card::BurningAnger;
    const LAND: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The returning Thopter has dealt no combat damage")
            .interaction(&[BLINK])
            .battlefield(P0, &[HOPE, LAND, LAND])
            .hand(P0, &[BLINK, LAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HOPE),
                advance_to(1, TurnStep::PostcombatMain),
                ME.can_activate(HOPE, true),
                ME.casts(BLINK),
                Resolve,
                ME.controls(HOPE, 1),
                ME.can_activate(HOPE, false),
            ]),
        Scenario::new("Dealing noncombat damage does not permit the sacrifice")
            .interaction(&[ANGER])
            .battlefield(P0, &[HOPE, Card::Mountain, LAND, LAND, LAND, LAND])
            .hand(P0, &[ANGER, LAND])
            .actions(&[
                ME.casts(ANGER),
                Resolve,
                ME.activates_granted(HOPE, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.can_activate(HOPE, false),
            ]),
        Scenario::new("A blinked Hope of Ghirapur no longer remembers the player it damaged")
            .interaction(&[Card::Cloudshift, Card::Shock])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::HopeOfGhirapur, Card::Plains])
            .hand(P0, &[Card::Cloudshift])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::Shock])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::choose(P0, DecisionKind::Attacker, Card::HopeOfGhirapur),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::cast(P0, Card::Cloudshift),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::ActivationAvailable {
                    player: P0,
                    card: Card::HopeOfGhirapur,
                    available: false,
                }),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, Card::Shock),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 18,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::HopeOfGhirapur,
                    count: 1,
                }),
            ]),
    ];
}
