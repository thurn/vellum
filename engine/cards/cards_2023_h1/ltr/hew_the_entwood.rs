// Generated from the card store by `just card header`: notes go below the end marker.
//! Hew the Entwood {3}{R}{R}
//! Sorcery
//!
//! Sacrifice any number of lands. Reveal the top X cards of your library, where X is the number of
//! lands sacrificed this way. Choose any number of artifact and/or land cards revealed this way.
//! Put all nonland cards chosen this way onto the battlefield, then put all land cards chosen this
//! way onto the battlefield tapped, then put the rest on the bottom of your library in a random
//! order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN: Choose = Choose {
    count: u8::MAX,
    up_to: true,
    filter: Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
    to: PutTo::BattlefieldLandsTapped,
    different: None,
};

pub static CARD: CardDef = Printed::HewTheEntwood
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_any_number(
            you(),
            permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            Prompt::new(Purpose::Sacrifice),
        ),
        sacrifice(those()),
        Effect::Dig {
            player: you(),
            library: None,
            look: Amount::ThatMany,
            take: Taken::ChooseRevealed(&CHOSEN),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
