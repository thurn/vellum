// Generated from the card store by `just card header`: notes go below the end marker.
//! Quark, Humble Proprietor {2}{R}
//! Legendary Creature — Ferengi Rogue, 1/2
//!
//! You can't sacrifice Treasure tokens.
//! At the beginning of each upkeep, create a Treasure token. (It's an artifact with "{T}, Sacrifice
//! this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const YOUR_TREASURE_TOKENS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Treasure),
    Filter::Token,
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::QuarkHumbleProprietor
    .abilities(&[
        Ability::rule_change(&you_cant_sacrifice(YOUR_TREASURE_TOKENS)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const QUARK: &str = Card::QuarkHumbleProprietor;
    const TREASURE: &str = "Treasure Token";
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A cost takes your other artifact and never the Treasure")
            .interaction(&[Card::Atog])
            .battlefield(P0, &[QUARK, Card::Atog, Prop::Artifact])
            .permanents(P0, &[Permanent::token(TREASURE)])
            .actions(&[
                ME.activates(Card::Atog, 0),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Artifact, 1),
                ME.controls(TREASURE, 1),
                ME.can_activate(Card::Atog, false),
            ]),
        Scenario::new("An opponent still sacrifices their Treasure")
            .interaction(&[Card::Atog])
            .battlefield(P0, &[Card::Atog])
            .permanents(P0, &[Permanent::token(TREASURE)])
            .battlefield(P1, &[QUARK])
            .actions(&[
                ME.activates(Card::Atog, 0),
                Resolve,
                ME.controls(TREASURE, 0),
                ME.pt(Card::Atog, 3, 4),
            ]),
    ];
}
