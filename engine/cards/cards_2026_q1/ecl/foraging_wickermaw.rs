// Generated from the card store by `just card header`: notes go below the end marker.
//! Foraging Wickermaw {2}
//! Artifact Creature — Scarecrow, 1/3
//!
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
//! {1}: Add one mana of any color. This creature becomes that color until end of turn. Activate
//! only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForagingWickermaw
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::mana_then(
            Cost::mana(mana("{1}")),
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                modify(
                    this(),
                    &[Modification::ColorOfManaProduced],
                    Duration::EndOfTurn,
                ),
            ]),
        )
        .once_each_turn(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WICKERMAW: &str = Card::ForagingWickermaw;

    pub const SCENARIOS: &[Scenario] = &[
        // Only the Wickermaw makes red mana, so casting the Goblin activates its ability.
        Scenario::new("Foraging Wickermaw becomes the color of the mana that pays for a spell")
            .interaction(&[Card::RagingGoblin])
            .battlefield(P0, &[WICKERMAW, Card::Forest])
            .hand(P0, &[Card::RagingGoblin])
            .actions(&[
                ME.casts(Card::RagingGoblin),
                ME.tapped(Card::Forest, 1),
                ME.colored(Zone::Battlefield, WICKERMAW, Colors::RED),
                Resolve,
                ME.controls(Card::RagingGoblin, 1),
            ]),
    ];
}
