// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth's Mightiest Heroes {4}{G}{G}
//! Sorcery
//!
//! Teamwork 5 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 5 or more.)
//! Reveal the top eight cards of your library. You may put a creature card from among them onto the
//! battlefield. If this spell was cast using teamwork, put any number of creature cards from among
//! them onto the battlefield instead. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::CREATURE),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

static ANY: Choose = Choose {
    count: u8::MAX,
    up_to: true,
    filter: Filter::Types(Types::CREATURE),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

const fn reveal_eight(take: &'static Choose) -> Effect {
    Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(8),
        take: Taken::ChooseRevealed(take),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    }
}

pub static CARD: CardDef = Printed::EarthsMightiestHeroes
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Teamwork),
        &reveal_eight(&ANY),
        &reveal_eight(&ONE),
    ))])
    .casting(&[CastingOption::Teamwork(5)])
    .card();
