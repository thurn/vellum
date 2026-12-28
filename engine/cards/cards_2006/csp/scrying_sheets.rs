// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrying Sheets
//! Snow Land
//!
//! {T}: Add {C}.
//! {1}{S}, {T}: Look at the top card of your library. If that card is snow, you may reveal it and
//! put it into your hand. ({S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScryingSheets
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{S}"), &[CostPart::TAP])).effect(&sequence(&[
            look_at(you(), top_of_library(&Players::You, 1)),
            may_choose(
                you(),
                Objects::Matching(&those(), Filter::Supertypes(Supertypes::SNOW)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            reveal(those()),
            return_to_hand(those()),
        ])),
    ])
    .card();
