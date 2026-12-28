// Generated from the card store by `just card header`: notes go below the end marker.
//! Szadek, Lord of Secrets {3}{U}{U}{B}{B}
//! Legendary Creature — Vampire, 5/5
//!
//! Flying
//! If Szadek would deal combat damage to a player, instead put that many +1/+1 counters on Szadek
//! and that player mills that many cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SzadekLordOfSecrets
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(
        &Replacement::damage_to_player_for_counters_and_mill(
            &DamageMatch {
                source: Filter::OneOf(&Objects::This),
                to: Some(Recipients::Players(Players::EachPlayer)),
                combat: Some(true),
            },
            CounterKind::PlusOne,
        ),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SZADEK: &str = Card::SzadekLordOfSecrets;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Szadek gets five counters and mills five instead of its combat damage")
                .battlefield(P0, &[SZADEK])
                .library(P1, &[Card::Island; 9])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(SZADEK),
                    advance_to(1, TurnStep::EndOfCombat),
                    THEM.life(20),
                    THEM.has_cards(Zone::Library, 4),
                    ME.pt(SZADEK, 10, 10),
                ]),
        ];
}
