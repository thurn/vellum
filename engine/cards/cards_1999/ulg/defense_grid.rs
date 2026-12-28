// Generated from the card store by `just card header`: notes go below the end marker.
//! Defense Grid {2}
//! Artifact
//!
//! Each spell costs {3} more to cast except during its controller's turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefenseGrid
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Any,
        SpellCost::MoreOffTurn(3),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRID: &str = Card::DefenseGrid;
    const BOLT: &str = Card::LightningBolt;
    const MOUNTAIN: &str = Card::Mountain;

    /// P0, with these lands and Lightning Bolt in hand, may cast it on P1's turn. The Mountain that
    /// P1 can play keeps their priority a decision before and after.
    const fn off_turn(name: &'static str, lands: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[BOLT])
            .hand(P1, &[MOUNTAIN])
            .battlefield(P0, lands)
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a spell cast on its controller's own turn costs no more")
            .interaction(&[BOLT])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[GRID])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.tapped(MOUNTAIN, 1),
                Resolve,
                THEM.life(17),
            ]),
        // The caster's turn counts, not that of the player who controls Defense Grid.
        off_turn(
            "a spell cast on another player's turn costs {3} more whoever controls Defense Grid",
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[GRID])
        .actions(&[
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 4),
            THEM.life(17),
        ]),
        off_turn(
            "its own controller pays {3} more on another player's turn",
            &[GRID, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .actions(&[
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 4),
            THEM.life(17),
        ]),
        off_turn(
            "two of them each add {3}",
            &[
                GRID, GRID, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .actions(&[
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 7),
            THEM.life(17),
        ]),
    ];
}
