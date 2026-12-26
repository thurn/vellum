// Generated from the card store by `just card header`: notes go below the end marker.
//! Benefaction of Rhonas {2}{G}
//! Sorcery
//!
//! Reveal the top five cards of your library. You may put a creature card and/or an enchantment
//! card from among them into your hand. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::BenefactionOfRhonas
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(5),
        take: Taken::ChooseThenRevealed(
            &Choose {
                count: 1,
                up_to: true,
                filter: creature(),
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            &Choose {
                count: 1,
                up_to: true,
                filter: Filter::Types(Types::ENCHANTMENT),
                to: PutTo::Hand { reveal: false },
                different: None,
            },
        ),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
