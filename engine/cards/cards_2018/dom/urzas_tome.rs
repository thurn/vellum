// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Tome {2}
//! Artifact — Book
//!
//! {3}, {T}: Draw a card. Then discard a card unless you exile a historic card from your graveyard.
//! (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasTome
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&sequence(&[
            draw(you(), 1),
            may_choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Historic),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            if_then(Condition::Not(&Condition::Did), &discard(you(), 1)),
        ])),
    ])
    .card();
