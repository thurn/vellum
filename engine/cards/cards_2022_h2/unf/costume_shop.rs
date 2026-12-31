// Generated from the card store by `just card header`: notes go below the end marker.
//! Costume Shop
//! Artifact — Attraction
//!
//! Visit — You may put a sticker on a nonland permanent you own.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CostumeShop
    .abilities(&[visit(&may_put_sticker(nonland_permanent_you_own()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHOP: &str = Card::CostumeShop;
    /// "Eldrazi Guacamole Tightrope": its first picture is in place 3.
    const SHEET: &[SheetId] = &[SheetId::new(1)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a visit to Costume Shop puts a sticker on a permanent you own")
            .battlefield(P0, &[SHOP, Card::GrizzlyBears])
            .sticker_sheets(P0, SHEET)
            .visits(P0, 6)
            .actions(&[
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.puts_sticker(0, 3),
                ME.has(Zone::Battlefield, SHOP, 1),
            ]),
        // The Attraction is itself a nonland permanent, so it needs no other.
        Scenario::new("a visit to Costume Shop may put a sticker on Costume Shop itself")
            .battlefield(P0, &[SHOP])
            .sticker_sheets(P0, SHEET)
            .visits(P0, 6)
            .actions(&[
                Resolve,
                ME.puts_sticker(0, 3),
                ME.has(Zone::Battlefield, SHOP, 1),
            ]),
        Scenario::new("a visit to Costume Shop asks nothing of a player with no sticker sheets")
            .battlefield(P0, &[SHOP, Card::GrizzlyBears])
            .visits(P0, 6)
            .actions(&[Resolve, ME.has(Zone::Battlefield, SHOP, 1)]),
    ];
}
