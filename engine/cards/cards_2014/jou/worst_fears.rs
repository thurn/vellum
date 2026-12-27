// Generated from the card store by `just card header`: notes go below the end marker.
//! Worst Fears {7}{B}
//! Sorcery
//!
//! You control target player during that player's next turn. Exile Worst Fears. (You see all cards
//! that player could see and make all decisions for them.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorstFears
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[control_player(target_player()), exile(this())]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WORST_FEARS: &str = Card::WorstFears;

    pub const SCENARIOS: &[Scenario] = &[
        // P0 gives P1 an extra turn, which is the turn P0 controls: P0 casts P1's Oust there,
        // at P1's own creature.
        Scenario::new("Worst Fears controls the targeted player's extra turn")
            .interaction(&[Card::TimeWarp])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Card::Plains, Prop::Flier])
            .hand(P0, &[WORST_FEARS, Card::TimeWarp])
            .hand(P1, &[Prop::Sorcery])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(WORST_FEARS),
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Exile, WORST_FEARS, 1),
                ME.casts(Card::TimeWarp),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.has(Zone::Library, Prop::Flier, 1),
                THEM.life(23),
            ]),
    ];
}
