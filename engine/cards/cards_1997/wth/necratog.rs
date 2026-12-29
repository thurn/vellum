// Generated from the card store by `just card header`: notes go below the end marker.
//! Necratog {1}{B}{B}
//! Creature — Atog, 1/2
//!
//! Exile the top creature card of your graveyard: this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necratog
    .abilities(&[
        Ability::activated(Cost::part(&CostPart::exile_top_of_graveyard(
            Filter::Types(Types::CREATURE),
        )))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NECRATOG: &str = Card::Necratog;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Necratog exiles the creature card nearest the top")
                .battlefield(P0, &[NECRATOG])
                // A land to play, so that the player is given priority.
                .hand(P0, &[Card::Island])
                .graveyard(
                    P0,
                    &[
                        Card::Island,
                        Prop::Vanilla,
                        Card::Swamp,
                        Card::CirclingVultures,
                    ],
                )
                .interaction(&[Card::CirclingVultures])
                .actions(&[
                    ME.activates(NECRATOG, 0),
                    ME.has(Zone::Exile, Prop::Vanilla, 1),
                    ME.has(Zone::Graveyard, Card::Island, 1),
                    ME.has(Zone::Graveyard, Card::CirclingVultures, 1),
                    ME.activates(NECRATOG, 0),
                    ME.has(Zone::Exile, Card::CirclingVultures, 1),
                    Resolve,
                    Resolve,
                    ME.pt(NECRATOG, 5, 6),
                    ME.can_activate(NECRATOG, false),
                ]),
        ];
}
