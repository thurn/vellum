// Generated from the card store by `just card header`: notes go below the end marker.
//! Sengir Nosferatu {3}{B}{B}
//! Creature — Vampire, 4/4
//!
//! Flying
//! {1}{B}, Exile this creature: Create a 1/2 black Bat creature token with flying. It has "{1}{B},
//! Sacrifice this token: Return an exiled card named Sengir Nosferatu to the battlefield under its
//! owner's control."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BAT: CardDef = Token::BatTokenB12
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            choose(
                you(),
                Objects::All {
                    zone: Zone::Exile,
                    filter: Filter::Named("Sengir Nosferatu"),
                },
                Prompt::new(Purpose::Choose).most(1),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), owner_of(those()))),
        ])),
    ])
    .card();

pub static CARD: CardDef =
    Printed::SengirNosferatu
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::EXILE]))
                .effect(&create_tokens(you(), &BAT, 1)),
        ])
        .card()
        .creating(&[&BAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
