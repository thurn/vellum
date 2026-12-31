// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Lannery Storm {2}{R}
//! Legendary Creature — Human Pirate, 2/2
//!
//! Haste
//! Whenever Captain Lannery Storm attacks, create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
//! Whenever you sacrifice a Treasure, Captain Lannery Storm gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread b9dd21a702cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CaptainLanneryStorm
    .keywords(Keywords::HASTE)
    .abilities(&[
        whenever_attacks(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Treasure)),
                )
            },
        )
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LANNERY: &str = Card::CaptainLanneryStorm;
    const DISPUTE: &str = Card::DeadlyDispute;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // Sacrificing a Treasure counts even when it isn't tapped for mana.
        Scenario::new("Sacrificing a Treasure to Deadly Dispute pumps Captain Lannery Storm")
            .interaction(&[DISPUTE])
            .battlefield(P0, &[LANNERY, SWAMP, SWAMP])
            .permanents(P0, &[Permanent::token("Treasure Token")])
            .hand(P0, &[DISPUTE])
            .library(P0, &[SWAMP, SWAMP])
            .actions(&[
                ME.casts(DISPUTE),
                ME.chooses(DecisionKind::ChooseObject, "Treasure Token"),
                Resolve,
                ME.pt(LANNERY, 3, 2),
            ]),
    ];
}
