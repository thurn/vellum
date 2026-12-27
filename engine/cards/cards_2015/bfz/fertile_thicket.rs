// Generated from the card store by `just card header`: notes go below the end marker.
//! Fertile Thicket
//! Land
//!
//! This land enters tapped.
//! When this land enters, you may look at the top five cards of your library. If you do, reveal up
//! to one basic land card from among them, then put that card on top of your library and the rest
//! on the bottom in any order.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

const CHOOSE_BASIC: Choose = Choose {
    count: 1,
    up_to: true,
    filter: BASIC_LAND,
    to: PutTo::RevealOnTop,
    different: None,
};

pub static CARD: CardDef = Printed::FertileThicket
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::May {
            player: Players::You,
            effect: &Effect::Dig {
                player: Players::You,
                library: None,
                look: Amount::Fixed(5),
                take: Taken::Choose(&CHOOSE_BASIC),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Any),
            },
        }),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
