// Generated from the card store by `just card header`: notes go below the end marker.
//! See the Unwritten {4}{G}{G}
//! Sorcery
//!
//! Reveal the top eight cards of your library. You may put a creature card from among them onto the
//! battlefield. Put the rest into your graveyard.
//! Ferocious — If you control a creature with power 4 or greater, you may put two creature cards
//! onto the battlefield instead of one.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeeTheUnwritten
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::InZone(Zone::Battlefield),
                power_at_least(4),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(8),
            take: Taken::ChooseRevealed(&Choose {
                count: 2,
                up_to: true,
                filter: Filter::Types(Types::CREATURE),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        },
        &Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(8),
            take: Taken::ChooseRevealed(&Choose {
                count: 1,
                up_to: true,
                filter: Filter::Types(Types::CREATURE),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        },
    ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Ferocious")])
    .card();
