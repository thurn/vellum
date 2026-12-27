// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuktuk the Explorer {2}{R}
//! Legendary Creature — Goblin, 1/1
//!
//! Haste
//! When Tuktuk the Explorer dies, create Tuktuk the Returned, a legendary 5/5 colorless Goblin
//! Golem artifact creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// The token's type line in the card store lacks "Legendary": its own text says that it is.
static RETURNED: CardDef = Token::TuktukTheReturned
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddSupertypes(Supertypes::LEGENDARY)],
    })])
    .card();
pub static CARD: CardDef = Printed::TuktukTheExplorer
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &RETURNED, 1))])
    .card()
    .creating(&[&RETURNED]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The token of Tuktuk the Explorer is legendary")
                .hand(
                    P0,
                    &[
                        Card::TuktukTheExplorer,
                        Card::TuktukTheExplorer,
                        Card::TuktukTheExplorer,
                    ],
                )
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
                        Card::Mountain,
                    ],
                )
                .actions(&[
                    ME.casts(Card::TuktukTheExplorer),
                    Resolve,
                    ME.casts(Card::TuktukTheExplorer),
                    Resolve,
                    Resolve,
                    ME.controls("Tuktuk the Returned", 1),
                    ME.casts(Card::TuktukTheExplorer),
                    Resolve,
                    Resolve,
                    ME.controls("Tuktuk the Returned", 1),
                    ME.has(Zone::Graveyard, Card::TuktukTheExplorer, 2),
                ]),
        ];
}
