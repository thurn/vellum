// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Dead {3}{B}
//! Creature — Zombie, 2/2
//!
//! When this creature enters, create a 1/1 white Spirit creature token with flying.
//! {1}{B}, Discard two cards: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Haunted Dead
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HauntedDead
    .abilities(&[
        when_enters(&create_tokens(you(), &SPIRIT, 1)),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    filter: Filter::Any,
                    other: false,
                    measure: Measure::Count(2),
                },
            )],
        ))
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
