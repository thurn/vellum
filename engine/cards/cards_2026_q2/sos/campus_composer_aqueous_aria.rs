// Generated from the card store by `just card header`: notes go below the end marker.
//! Campus Composer {3}{U}
//! Creature — Merfolk Bard, 3/4
//!
//! Ward {2}
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Aqueous Aria {4}{U}
//! Sorcery
//!
//! Create a 3/3 blue and red Elemental creature token with flying.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOKEN: CardDef = Token::ElementalTokenUr33.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = card_with_shape(
    Card::CampusComposerAqueousAria,
    PrintedShape::CampusComposer,
    &[
        Printed::CampusComposer.abilities(&[
            Ability::ward(Cost::mana(mana("{2}"))),
            Ability::replacing(&Replacement::ENTERS_PREPARED),
        ]),
        Printed::AqueousAria.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &TOKEN,
            1,
        ))]),
    ],
)
.creating(&[&TOKEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::CampusComposerAqueousAria;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Aqueous Aria creates a 3/3 Elemental")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Island; 9])
        .actions(&[
            ME.casts("Campus Composer"),
            Resolve,
            ME.casts_face("Aqueous Aria", FaceIx::BACK),
            Resolve,
            ME.controls("Elemental Token", 1),
            ME.token_pt("Elemental Token", 3, 3),
        ])];
}
