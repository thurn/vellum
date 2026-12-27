// Generated from the card store by `just card header`: notes go below the end marker.
//! Second Harvest {2}{G}{G}
//! Instant
//!
//! For each token you control, create a token that's a copy of that permanent.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each token you control", creature or not.
const TOKENS: Objects = permanents(Filter::All(&[Filter::Token, yours()]));

pub static CARD: CardDef = Printed::SecondHarvest
    .abilities(&[Ability::spell().effect(&create_copy(you(), TOKENS))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARVEST: &str = Card::SecondHarvest;
    const FOREST: &str = Card::Forest;
    const WARDEN: &str = Card::SoulWarden;
    const BUTCHER: &str = "Lambholt Butcher";
    const COLLAR: &str = Card::BasiliskCollar;
    const TREASON: &str = Card::ActOfTreason;
    const PARALLEL: &str = Card::ParallelLives;
    const LANDS: &[&str] = &[FOREST, FOREST, FOREST, FOREST];
    const TREASON_LANDS: &[&str] = &[
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];
    const OWNER: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] = &[
        // Lands, artifacts and transformed tokens are copied. The copies enter at once, so the
        // Soul Warden token sees two creatures enter and its copy sees one.
        Scenario::new("Second Harvest copies every token you control at once, creature or not")
            .interaction(&[COLLAR, Card::LambholtPacifist, WARDEN])
            .graveyard(P0, &[COLLAR, Card::LambholtPacifist, WARDEN])
            .battlefield(P0, LANDS)
            .permanents(
                P0,
                &[
                    Permanent::token(FOREST),
                    Permanent::token(COLLAR),
                    Permanent::token(Card::LambholtPacifist).transformed(),
                    Permanent::token(WARDEN),
                ],
            )
            .hand(P0, &[HARVEST])
            .actions(&[
                ME.casts(HARVEST),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, WARDEN),
                ME.chooses(DecisionKind::TriggerOrder, WARDEN),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(FOREST, 6),
                ME.controls(COLLAR, 2),
                ME.controls(BUTCHER, 2),
                ME.controls(WARDEN, 2),
                ME.life(23),
            ]),
        Scenario::new("Second Harvest's copies are doubled by Parallel Lives")
            .interaction(&[PARALLEL, WARDEN])
            .graveyard(P0, &[WARDEN])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, PARALLEL])
            .permanents(P0, &[Permanent::token(WARDEN)])
            .hand(P0, &[HARVEST])
            .actions(&[ME.casts(HARVEST), Resolve, ME.controls(WARDEN, 3)]),
        // The third player owns the token and no longer controls it; the second is neither.
        Scenario::new("Second Harvest copies a token another player owns and you control")
            .interaction(&[TREASON, WARDEN])
            .seats(3)
            .graveyard(P2, &[WARDEN])
            .battlefield(P0, TREASON_LANDS)
            .permanents(P2, &[Permanent::token(WARDEN)])
            .hand(P0, &[TREASON, HARVEST])
            .actions(&[
                ME.casts(TREASON),
                Resolve,
                ME.casts(HARVEST),
                Resolve,
                ME.controls(WARDEN, 2),
                THEM.controls(WARDEN, 0),
                OWNER.controls(WARDEN, 0),
            ]),
    ];
}
