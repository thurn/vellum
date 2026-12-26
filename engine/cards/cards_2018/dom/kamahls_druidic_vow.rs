// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamahl's Druidic Vow {X}{G}{G}
//! Legendary Sorcery
//!
//! (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
//! Look at the top X cards of your library. You may put any number of land and/or legendary
//! permanent cards with mana value X or less from among them onto the battlefield. Put the rest
//! into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamahlsDruidicVow
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::X,
        take: Taken::Choose(&Choose {
            count: u8::MAX,
            up_to: true,
            filter: Filter::All(&[
                mana_value_at_most_x(),
                Filter::AnyOf(&[
                    Filter::Types(Types::LAND),
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                ]),
            ]),
            to: PutTo::Battlefield { tapped: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
