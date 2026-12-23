// Generated from the card store by `just card header`: notes go below the end marker.
//! Cid, Timeless Artificer {2}{W}{U}
//! Legendary Creature — Human Artificer, 4/4
//!
//! Artifact creatures and Heroes you control get +1/+1 for each Artificer you control and each
//! Artificer card in your graveyard.
//! A deck can have any number of cards named Cid, Timeless Artificer.
//! Cycling {W}{U} ({W}{U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artificer you control and each Artificer card in your graveyard."
const ARTIFICERS: Amount = Amount::Sum(
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Artificer),
        yours(),
    ]))),
    &Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Subtype(Subtype::Artificer),
    )),
);

pub static CARD: CardDef = Printed::CidTimelessArtificer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::All(&[creature(), Filter::Types(Types::ARTIFACT)]),
                    Filter::Subtype(Subtype::Hero),
                ]),
                yours(),
            ])),
            condition: None,
            modifications: &[Modification::plus_pt_by(&ARTIFICERS, &ARTIFICERS)],
        }),
        Ability::ANY_NUMBER_IN_DECK,
        Ability::cycling(mana("{W}{U}")),
    ])
    .card();
