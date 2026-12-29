// Generated from the card store by `just card header`: notes go below the end marker.
//! Will of the Temur {5}{U}
//! Sorcery
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Create a token that's a copy of target permanent, except it's a 4/4 Dragon creature with
//! flying in addition to its other types.
//! • Target player draws cards equal to the greatest mana value among permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROLS_COMMANDER: Condition =
    exists(&permanents(Filter::All(&[yours(), Filter::Commander])));

pub static CARD: CardDef = Printed::WillOfTheTemur
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &create_copy_except(you(), target(), ExceptIx::new(0)),
                &[TargetSpec::permanent(Filter::Any)],
            ),
            Mode::new(
                &Effect::Draw {
                    player: target_player(),
                    count: Amount::Greatest(Stat::ManaValue, &permanents(yours())),
                },
                &[TargetSpec::player()],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: CONTROLS_COMMANDER,
            max: 2,
            optional: true,
        }),
    )])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(4, 4),
        CopyChange::AddSubtype(Subtype::Dragon),
        CopyChange::AddCardTypes(Types::CREATURE),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILL: &str = Card::WillOfTheTemur;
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
        .library(P0, &[Card::Island; 8])
        .library(P1, &[Card::Plains; 6])
        .library(P2, &[Card::Forest; 6]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled(
            "Will of the Temur copies an artifact as a 4/4 Dragon creature and counts its mana value",
        )
        .battlefield(
            P0,
            &[
                COMMANDER,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[Prop::Artifact])
        .hand(P0, &[WILL])
        .actions(&[
            ME.casts(WILL),
            mode(ME, 0),
            mode(ME, 1),
            ME.targets(Prop::Artifact),
            ME.targets_player(ME),
            Resolve,
            // Copy of Prop::Artifact is an artifact creature (4/4 Dragon with flying) under P0's
            // control; Mode 2 draws cards equal to greatest mana value among P0's permanents.
            ME.controls(Prop::Artifact, 1),
        ]),
    ];
}
