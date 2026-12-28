// Generated from the card store by `just card header`: notes go below the end marker.
//! Thieves' Auction {4}{R}{R}{R}
//! Sorcery
//!
//! Exile all nontoken permanents. Starting with you, each player chooses one of the exiled cards
//! and puts it onto the battlefield tapped under their control. Repeat this process until all cards
//! exiled this way have been chosen.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThievesAuction
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(Filter::Not(&Filter::Token))),
        Effect::Choice(ChoiceEffect::DraftExiled { tapped: true }),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUCTION: &str = Card::ThievesAuction;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const FIRE: &str = Card::Firebreathing;
    const LANDS: [&str; 7] = [Card::Mountain; 7];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Thieves' Auction has its caster choose first, and the cards enter tapped")
            .battlefield(P0, &LANDS)
            .battlefield(P1, &[GIANT, BEARS])
            .hand(P0, &[AUCTION])
            .actions(&[
                ME.casts(AUCTION),
                Resolve,
                ME.picks(GIANT),
                THEM.picks(BEARS),
                ME.tapped(Card::Mountain, 4),
                ME.controls(GIANT, 1),
                ME.tapped(GIANT, 1),
                THEM.controls(BEARS, 1),
                ME.controls(Card::Mountain, 4),
                THEM.controls(Card::Mountain, 3),
            ]),
        Scenario::new("An Aura with nothing to enchant is chosen and stays exiled")
            .interaction(&[FIRE])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    BEARS,
                ],
            )
            .hand(P0, &[FIRE, AUCTION])
            .actions(&[
                ME.casts(FIRE),
                Resolve,
                ME.casts(AUCTION),
                Resolve,
                ME.picks(FIRE),
                THEM.picks(BEARS),
                ME.has(Zone::Exile, FIRE, 1),
                THEM.controls(BEARS, 1),
            ]),
    ];
}
