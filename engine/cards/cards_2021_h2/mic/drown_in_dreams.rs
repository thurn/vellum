// Generated from the card store by `just card header`: notes go below the end marker.
//! Drown in Dreams {X}{2}{U}
//! Instant
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Target player draws X cards.
//! • Target player mills twice X cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWICE_X: Amount = Amount::Times(2, &Amount::X);

pub static CARD: CardDef = Printed::DrownInDreams
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &Effect::Draw {
                    player: target_player(),
                    count: Amount::X,
                },
                &[TargetSpec::player()],
            ),
            Mode::new(
                &Effect::Mill {
                    player: target_player(),
                    count: TWICE_X,
                },
                &[TargetSpec::player()],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DROWN: &str = Card::DrownInDreams;
    const ISLAND: &str = Card::Island;
    const THIRD: Player = Player(P2);

    const fn mode(index: u64) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: index })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("With a commander, one opponent draws X and another mills twice X")
                .seats(3)
                .format(GameFormat::Commander)
                .command_zone(P0, &[])
                .command_zone(P1, &[Prop::Flier])
                .command_zone(P2, &[Prop::GreenCreature])
                .commander(P0, Prop::Vanilla)
                .battlefield(P0, &[Prop::Vanilla, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
                .library(P1, &[ISLAND; 6])
                .library(P2, &[ISLAND; 6])
                .hand(P0, &[DROWN])
                .actions(&[
                    ME.casts(DROWN),
                    mode(0),
                    mode(1),
                    ME.x(2),
                    ME.targets_player(THEM),
                    ME.targets_player(THIRD),
                    Resolve,
                    THEM.has_cards(Zone::Hand, 2),
                    THIRD.has(Zone::Graveyard, ISLAND, 4),
                ]),
        ];
}
