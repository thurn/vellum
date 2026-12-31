// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaman en-Kor {1}{W}
//! Creature — Kor Cleric Shaman, 1/2
//!
//! {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target
//! creature you control instead.
//! {1}{W}: The next time a source of your choice would deal damage to target creature this turn,
//! that damage is dealt to this creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamanEnKor
    .abilities(&[
        Ability::activated(Cost::mana(mana("{0}")))
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&redirect_next_from_this(1, target())),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::creature())
            .effect(&redirect_next_event_from_chosen_source_to_target(
                Recipients::Permanents(Objects::This),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Shaman en-Kor takes a Lightning Bolt aimed at another creature")
                .interaction(&[Card::LightningBolt, Card::SilvercoatLion])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Mountain])
                .hand(P0, &[Card::LightningBolt])
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[
                        Card::ShamanEnKor,
                        Card::Plains,
                        Card::Plains,
                        Card::SilvercoatLion,
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::LightningBolt),
                    Action::choose(P0, DecisionKind::Target, Card::SilvercoatLion),
                    Action::activate(P1, Card::ShamanEnKor, 1),
                    Action::choose(P1, DecisionKind::Target, Card::SilvercoatLion),
                    Action::pass(P1),
                    Action::choose(P1, DecisionKind::ChooseObject, Card::LightningBolt),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::SilvercoatLion,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::ShamanEnKor),
                        count: 1,
                    }),
                ]),
        ];
}
