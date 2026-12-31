// Generated from the card store by `just card header`: notes go below the end marker.
//! Dynaheir, Invoker Adept {1}{U}{R}{W}
//! Legendary Creature — Human Wizard, 4/4
//!
//! Haste
//! You may activate abilities of other creatures you control as though those creatures had haste.
//! {T}: When you next activate an ability that isn't a mana ability this turn by spending four or
//! more mana to activate it, copy that ability. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AS_THOUGH_HASTY: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::Other(&permanents(creature_you_control())),
        rule: PermanentRule::ActivateAsThoughHasty,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::DynaheirInvokerAdept
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&AS_THOUGH_HASTY),
        Ability::activated(Cost::TAP).effect(&delay(2)),
        Ability::triggered(&Trigger::activates_spending(Players::You, 4).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Dynaheir copies an ability activated by spending four or more mana")
                .interaction(&[Card::AcolyteOfXathrid, Card::BattlefieldButcher])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::DynaheirInvokerAdept,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .hand(P0, &[Card::AcolyteOfXathrid, Card::BattlefieldButcher])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::activate(P0, Card::DynaheirInvokerAdept, 1),
                    Action::cast(P0, Card::AcolyteOfXathrid),
                    Action::activate(P0, Card::AcolyteOfXathrid, 0),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::cast(P0, Card::BattlefieldButcher),
                    Action::activate(P0, Card::BattlefieldButcher, 0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 15,
                    }),
                ]),
        ];
}
