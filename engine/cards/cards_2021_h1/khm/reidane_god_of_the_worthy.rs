// Generated from the card store by `just card header`: notes go below the end marker.
//! Reidane, God of the Worthy {2}{W}
//! Legendary Creature — God, 2/3
//!
//! Flying, vigilance
//! Snow lands your opponents control enter tapped.
//! Noncreature spells your opponents cast with mana value 4 or greater cost {2} more to cast.
//!
//! Valkmira, Protector's Shield {3}{W}
//! Legendary Artifact
//!
//! If a source an opponent controls would deal damage to you or a permanent you control, prevent 1
//! of that damage.
//! Whenever you or another permanent you control becomes the target of a spell or ability an
//! opponent controls, counter that spell or ability unless its controller pays {1}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Damage a source an opponent controls would deal to you or a permanent you control.
static TO_YOURS: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::EachOpponent),
    to: Some(Recipients::Both(
        Players::You,
        permanents(Filter::Whose(&Players::You)),
    )),
    combat: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::ReidaneGodOfTheWorthy,
    PrintedShape::ReidaneGodOfTheWorthy,
    &[
        Printed::ReidaneGodOfTheWorthy
            .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
            .abilities(&[
                Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
                    Filter::Supertypes(Supertypes::SNOW),
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                Ability::rule_change(&RuleChange::spell_costs(
                    Players::EachOpponent,
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                        Filter::stat(Stat::ManaValue, Comparison::AtLeast, StatValue::Number(4)),
                    ]),
                    SpellCost::More(2),
                )),
            ]),
        Printed::ValkmiraProtectorsShield.abilities(&[
            Ability::replacing(&Replacement::prevents_some_damage(&TO_YOURS, 1)),
            Ability::triggered(
                &Trigger::YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY
                    .whose(Players::EachOpponent)
                    .also(
                        &const {
                            Trigger::of(
                                TriggerEvent::BecomesTargetOfSpellOrAbility,
                                vellum_card::Subject::Another(Filter::Whose(&Players::You)),
                            )
                            .whose(Players::EachOpponent)
                        },
                    ),
            )
            .effect(&unless(
                &counter(Objects::TriggeredOn),
                controller_of(Objects::TriggeredOn),
                Cost::mana(mana("{1}")),
            )),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "test-battlefield-musthaveabilitiesfromonesideonly",
    )
    .titled("only the face of Reidane that is on the battlefield slows snow lands or raises costs")
    .interaction(&["Lightning Bolt"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Mountain"])
    .hand(P0, &["Snow-Covered Forest", "Lightning Bolt"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Reidane, God of the Worthy"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::PlayLand {
            player: P0,
            card: "Snow-Covered Forest",
        },
        Action::cast(P0, "Lightning Bolt"),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Tapped {
            player: P0,
            card: "Snow-Covered Forest",
            count: 1,
        }),
        Action::assert(Assertion::Tapped {
            player: P1,
            card: "Snow-Covered Forest",
            count: 0,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 17,
        }),
    ])];
}
