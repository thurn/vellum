// Generated from the card store by `just card header`: notes go below the end marker.
//! Will of the Abzan {3}{B}
//! Sorcery
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Any number of target opponents each sacrifice a creature with the greatest power among
//! creatures that player controls and lose 3 life.
//! • Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROLS_COMMANDER: Condition =
    exists(&permanents(Filter::All(&[yours(), Filter::Commander])));

pub static CARD: CardDef = Printed::WillOfTheAbzan
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    sacrifice_chosen(
                        target_player(),
                        Filter::All(&[
                            creature(),
                            Filter::GreatestOfController(Stat::Power, Types::CREATURE),
                        ]),
                        1,
                    ),
                    lose_life(target_player(), 3),
                ]),
                &[TargetSpec::opponent().range(0, u8::MAX)],
            ),
            Mode::new(
                &return_to_battlefield(target()),
                &[TargetSpec::graveyard_card(Filter::All(&[
                    creature(),
                    yours(),
                ]))],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: CONTROLS_COMMANDER,
            max: 2,
            optional: true,
        }),
    )])
    .wordings(&[Wording::of(0)
        .says_that_player_controls()
        .joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILL: &str = Card::WillOfTheAbzan;
    const COMMANDER: &str = Prop::Vanilla;

    const fn mode(player: Player, index: u64) -> Action {
        player.answers(DecisionKind::Mode, Pick::Number { n: index })
    }

    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[COMMANDER])
        .command_zone(P1, &[Prop::Flier])
        .command_zone(P2, &[Prop::GreenCreature])
        .library(P0, &[Card::Swamp; 6])
        .library(P1, &[Card::Plains; 6])
        .library(P2, &[Card::Forest; 6]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("Will of the Abzan can target zero opponents and still resolve")
            .battlefield(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .hand(P0, &[WILL])
            .actions(&[
                ME.casts(WILL),
                ME.target_count(0),
                Resolve,
                THEM.controls(Prop::GreenWhiteCreature, 1),
                THEM.life(40),
            ]),
        POD.titled(
            "Will of the Abzan lets each targeted opponent choose among tied greatest power",
        )
        .command_zone(P0, &[])
        .commander(P0, COMMANDER)
        .battlefield(
            P0,
            &[
                COMMANDER,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
            ],
        )
        .battlefield(
            P1,
            &[Prop::GreenWhiteCreature, Prop::Flier, Prop::GreenCreature],
        )
        .graveyard(P0, &[Prop::GreenCreature])
        .hand(P0, &[WILL])
        .actions(&[
            ME.casts(WILL),
            mode(ME, 0),
            mode(ME, 1),
            ME.target_count(1),
            ME.targets_player(THEM),
            Resolve,
            // P1 has two 3-power creatures (3/3 and 3/1 flier) and a 2/2; P1 chooses between the
            // two 3-power creatures.
            THEM.picks(Prop::Flier),
            THEM.controls(Prop::Flier, 0),
            THEM.controls(Prop::GreenWhiteCreature, 1),
            THEM.life(37),
            ME.controls(Prop::GreenCreature, 1),
        ]),
    ];
}
