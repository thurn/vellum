// Generated from the card store by `just card header`: notes go below the end marker.
//! Infesting Radroach {2}{B}
//! Creature — Insect Mutant, 2/2
//!
//! Flying
//! This creature can't block.
//! Whenever this creature deals combat damage to a player, they get that many rad counters.
//! Whenever an opponent mills a nonland card, if this creature is in your graveyard, you may return
//! it to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfestingRadroach
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::AddPlayerCounters {
                player: that_player(),
                kind: CounterKind::Rad,
                count: Amount::Carried,
            },
        ),
        Ability::triggered(&const { Trigger::mills(Players::EachOpponent, nonland(), false) })
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Infesting Radroach stays in the graveyard when you mill yourself")
                .interaction(&[Card::StitchersSupplier, Card::Taiga, Card::GoblinPiker])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Swamp])
                .hand(P0, &[Card::StitchersSupplier])
                .graveyard(P0, &[Card::InfestingRadroach])
                .library(
                    P0,
                    &[
                        Card::Taiga,
                        Card::GoblinPiker,
                        Card::GoblinPiker,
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
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::StitchersSupplier),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 4,
                    }),
                ]),
        ];
}
