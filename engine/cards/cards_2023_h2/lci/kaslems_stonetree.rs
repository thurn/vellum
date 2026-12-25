// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaslem's Stonetree {2}{G}
//! Artifact
//!
//! When this artifact enters, look at the top six cards of your library. You may put a land card
//! from among them onto the battlefield tapped. Put the rest on the bottom in a random order.
//! Craft with Cave {5}{G} ({5}{G}, Exile this artifact, Exile a Cave you control or a Cave card
//! from your graveyard: Return this card transformed under its owner's control. Craft only as a
//! sorcery.)
//!
//! Kaslem's Strider
//! Artifact Creature — Golem, 5/5
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KaslemsStonetree,
    PrintedShape::KaslemsStonetree,
    &[
        Printed::KaslemsStonetree.abilities(&[
            when_enters(&Effect::Dig {
                player: you(),
                library: None,
                look: Amount::Fixed(6),
                take: Taken::Choose(&Choose {
                    count: 1,
                    up_to: true,
                    filter: land(),
                    to: PutTo::Battlefield { tapped: true },
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Random),
            }),
            Ability::craft(Cost::of(
                mana("{5}{G}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Subtype(Subtype::Cave),
                    Measure::Count(1),
                )),
            )),
        ]),
        Printed::KaslemsStrider,
    ],
);
