// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacian, Powerstone Engineer {5}{U}
//! Legendary Creature — Human Artificer, 3/6
//!
//! {T}, Tap X untapped artifacts you control: Look at the top X cards of your library. Put one of
//! those cards into your hand and the rest into your graveyard.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlacianPowerstoneEngineer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::tap_x(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
        ]))
        .effect(&dig_looking(
            you(),
            Amount::X,
            Taken::Choose(&Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            LibraryRest::Graveyard,
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
