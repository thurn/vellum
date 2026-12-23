// Generated from the card store by `just card header`: notes go below the end marker.
//! Barter in Blood {2}{B}{B}
//! Sorcery
//!
//! Each player sacrifices two creatures of their choice.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarterInBlood
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(each_player(), creature(), 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BARTER: &str = Card::BarterInBlood;

    pub const SCENARIOS: &[Scenario] = &[
        // Each player has three creatures and keeps the one they did not choose.
        Scenario::new("Barter in Blood takes two creatures of each player's choice")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[BARTER])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Vanilla,
                    Card::Ornithopter,
                    Card::GrizzlyBears,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla, Card::Ornithopter, Card::GrizzlyBears])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.casts(BARTER),
                Resolve,
                ME.picks(Prop::Vanilla),
                ME.picks(Card::Ornithopter),
                THEM.picks(Card::Ornithopter),
                THEM.picks(Card::GrizzlyBears),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Card::Ornithopter, 1),
                ME.controls(Card::GrizzlyBears, 1),
                THEM.has(Zone::Graveyard, Card::Ornithopter, 1),
                THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
