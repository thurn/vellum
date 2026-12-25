// Generated from the card store by `just card header`: notes go below the end marker.
//! Inscribed Tablet {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Reveal the top five cards of your library. Put a land card
//! from among them into your hand and the rest on the bottom of your library in a random order. If
//! you didn't put a card into your hand this way, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InscribedTablet
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                Effect::Dig {
                    player: you(),
                    library: None,
                    look: Amount::Fixed(5),
                    take: Taken::ChooseRevealed(&Choose {
                        count: 1,
                        up_to: false,
                        filter: Filter::Types(Types::LAND),
                        to: PutTo::Hand { reveal: false },
                        different: None,
                    }),
                    top: 0,
                    top_optional: false,
                    rest: LibraryRest::Bottom(LibraryOrder::Random),
                },
                if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
