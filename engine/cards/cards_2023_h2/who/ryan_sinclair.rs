// Generated from the card store by `just card header`: notes go below the end marker.
//! Ryan Sinclair {2}{R}
//! Legendary Creature — Human, 2/2
//!
//! Whenever Ryan attacks, exile cards from the top of your library until you exile a nonland card.
//! You may cast the exiled card without paying its mana cost if it's a spell with mana value less
//! than or equal to Ryan's power. Put the exiled cards not cast this way on the bottom of your
//! library in a random order.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Mana value less than or equal to Ryan's power": `free_below` is the first value too large.
const ABOVE_POWER: Amount = Amount::Plus(1, &Amount::Power(Objects::This));

pub static CARD: CardDef = Printed::RyanSinclair
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            Effect::ExileUntil {
                player: Players::You,
                matching: ExileMatch::Card {
                    filter: nonland(),
                    below: None,
                },
                when_found: &Effect::MayCast {
                    player: Players::You,
                    card: Objects::Those,
                    terms: &CastTerms::FREE,
                    free_below: Some(ABOVE_POWER),
                    copy: false,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: false,
                    instead: None,
                },
            },
            put_into_library(those(), LibraryPosition::BottomRandom),
        ])),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RYAN: &str = Card::RyanSinclair;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ryan Sinclair bottoms a card whose mana value is above his power")
            .battlefield(P0, &[RYAN])
            .library(P0, &[Card::Island, Prop::Flier, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RYAN),
                Resolve,
                ME.has(Zone::Exile, Prop::Flier, 0),
                ME.has(Zone::Library, Prop::Flier, 1),
                ME.has_cards(Zone::Library, 3),
            ]),
        Scenario::new("Ryan Sinclair attacks with an empty library and nothing happens")
            .battlefield(P0, &[RYAN])
            .library(P0, &[])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RYAN),
                Resolve,
                ME.has_cards(Zone::Library, 0),
                ME.life(20),
            ]),
    ];
}
