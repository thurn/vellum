// Generated from the card store by `just card header`: notes go below the end marker.
//! Myth Unbound {2}{G}
//! Enchantment
//!
//! Your commander costs {1} less to cast for each time it's been cast from the command zone this
//! game.
//! Whenever your commander is put into the command zone from anywhere, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MythUnbound
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::YOUR_COMMANDER_CARD,
            SpellCost::LessByItsOwn(&Amount::CastsOfCommander(this())),
        )),
        Ability::triggered(&Trigger::put_into_command_zone(Filter::YOUR_COMMANDER_CARD))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Myth Unbound takes {1} off the tax of a commander cast a second time")
                .interaction(&[Card::OviyaPashiriSageLifecrafter, Card::LightningBolt])
                .at(1, P0, TurnStep::PrecombatMain)
                .format(GameFormat::Commander)
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::MythUnbound,
                    ],
                )
                .command_zone(P0, &[Card::OviyaPashiriSageLifecrafter])
                .battlefield(P1, &[Card::Mountain])
                .hand(P1, &[Card::LightningBolt])
                .command_zone(P1, &[Prop::Vanilla])
                .actions(&[
                    Action::cast(P0, Card::OviyaPashiriSageLifecrafter),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, Card::LightningBolt),
                    Action::choose(P1, DecisionKind::Target, Card::OviyaPashiriSageLifecrafter),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::cast(P0, Card::OviyaPashiriSageLifecrafter),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::MythUnbound,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::OviyaPashiriSageLifecrafter,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Forest,
                        count: 3,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Forest,
                        count: 0,
                    }),
                ]),
        ];
}
