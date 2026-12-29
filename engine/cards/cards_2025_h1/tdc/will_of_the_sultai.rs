// Generated from the card store by `just card header`: notes go below the end marker.
//! Will of the Sultai {4}{G}
//! Sorcery
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Target player mills three cards. Return all land cards from your graveyard to the battlefield
//! tapped.
//! • Put X +1/+1 counters on target creature, where X is the number of lands you control. It gains
//! trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::PutOnto;

const CONTROLS_COMMANDER: Condition =
    exists(&permanents(Filter::All(&[yours(), Filter::Commander])));
const LANDS_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[
    yours(),
    Filter::Types(Types::LAND),
])));

pub static CARD: CardDef = Printed::WillOfTheSultai
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    mill(target_player(), 3),
                    put_onto_battlefield(&PutOnto {
                        tapped: true,
                        ..onto_battlefield(cards_in(
                            Zone::Graveyard,
                            &you(),
                            Filter::Types(Types::LAND),
                        ))
                    }),
                ]),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &sequence(&[
                    Effect::AddCounters {
                        objects: target(),
                        kind: CounterKind::PlusOne,
                        count: LANDS_YOU_CONTROL,
                    },
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::TRAMPLE)],
                        Duration::EndOfTurn,
                    ),
                ]),
                &[TargetSpec::creature()],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: CONTROLS_COMMANDER,
            max: 2,
            optional: true,
        }),
    )])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILL: &str = Card::WillOfTheSultai;
    const COMMANDER: &str = Prop::Vanilla;

    const fn mode(player: Player, index: u64) -> Action {
        player.answers(DecisionKind::Mode, Pick::Number { n: index })
    }

    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[])
        .commander(P0, COMMANDER)
        .command_zone(P1, &[Prop::Flier])
        .command_zone(P2, &[Prop::GreenCreature])
        .library(P0, &[Card::Forest; 6])
        .library(P1, &[Card::Plains; 6])
        .library(P2, &[Card::Swamp; 6]);

    pub const SCENARIOS: &[Scenario] = &[POD
        .titled(
            "Will of the Sultai returns your lands even when an opponent mills, then counts them",
        )
        .battlefield(
            P0,
            &[
                COMMANDER,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
            ],
        )
        .graveyard(P0, &[Card::Swamp, Card::Island])
        .hand(P0, &[WILL])
        .actions(&[
            ME.casts(WILL),
            mode(ME, 0),
            mode(ME, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, Card::Plains, 3),
            ME.controls(Card::Swamp, 1),
            ME.controls(Card::Island, 1),
            ME.tapped(Card::Swamp, 1),
            ME.tapped(Card::Island, 1),
            // 5 Forests + returned Swamp + returned Island = 7 counters on COMMANDER.
            ME.counters(COMMANDER, CounterKind::PlusOne, 7),
        ])];
}
