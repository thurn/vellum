// Generated from the card store by `just card header`: notes go below the end marker.
//! Zirda, the Dawnwaker {1}{R/W}{R/W}
//! Legendary Creature — Elemental Fox, 3/3
//!
//! Companion — Each permanent card in your starting deck has an activated ability. (If this card is
//! your chosen companion, you may put it into your hand from outside the game for {3} as a
//! sorcery.)
//! Abilities you activate that aren't mana abilities cost {2} less to activate. This effect can't
//! reduce the mana in that cost to less than one mana.
//! {1}, {T}: Target creature can't block this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHEAPER_ABILITIES: RuleChange = RuleChange::ability_costs(
    Players::You,
    AbilityCost {
        sources: AbilitySources::Any,
        mana_abilities: false,
        less: 2,
        min_mana: 1,
        more: 0,
        only: CostedAbilities::Any,
        targeting: None,
    },
);

pub static CARD: CardDef = Printed::ZirdaTheDawnwaker
    .abilities(&[
        Ability::companion(&DeckCondition {
            each: Filter::Types(Types::PERMANENT),
            has: Filter::HasActivatedAbility,
        }),
        Ability::rule_change(&CHEAPER_ABILITIES),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("zirda reduces the cost of cycling")
            .interaction(&["Barkhide Mauler"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Swamp", "Zirda, the Dawnwaker"])
            .hand(P0, &["Barkhide Mauler"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::activate(P0, "Barkhide Mauler", 0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Swamp",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Barkhide Mauler"),
                    count: 1,
                }),
            ]),
        Scenario::new("zirda never reduces an activation cost below one mana")
            .interaction(&["Igneous Golem"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Swamp", "Zirda, the Dawnwaker", "Igneous Golem"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::activate(P0, "Igneous Golem", 0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Swamp",
                    count: 1,
                }),
            ]),
    ];
}
