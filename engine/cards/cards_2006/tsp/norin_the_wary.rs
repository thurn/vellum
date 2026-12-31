// Generated from the card store by `just card header`: notes go below the end marker.
//! Norin the Wary {R}
//! Legendary Creature — Human Warrior, 2/1
//!
//! When a player casts a spell or a creature attacks, exile Norin. Return it to the battlefield
//! under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = sequence(&[exile(this()), delay_with(2, those())]);

pub static CARD: CardDef = Printed::NorinTheWary
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any)).effect(&JOINED_EFFECT_0),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&JOINED_EFFECT_0)
        .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A commander Norin left in exile returns at the next end step")
                .interaction(&[Card::LightningBolt])
                .at(1, P0, TurnStep::PrecombatMain)
                .format(GameFormat::Commander)
                .battlefield(P0, &[Card::Mountain, Card::Mountain])
                .hand(P0, &[Card::LightningBolt])
                .library(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .command_zone(P0, &[Card::NorinTheWary])
                .library(
                    P1,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .command_zone(P1, &[Prop::Vanilla])
                .actions(&[
                    Action::cast(P0, Card::NorinTheWary),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::LightningBolt),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::answer(P0, DecisionKind::YesNo, Pick::No),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::Upkeep,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::NorinTheWary,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::NorinTheWary),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::NorinTheWary),
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 37,
                    }),
                ]),
        ];
}
