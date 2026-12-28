// Generated from the card store by `just card header`: notes go below the end marker.
//! Isochron Scepter {2}
//! Artifact
//!
//! Imprint — When this artifact enters, you may exile an instant card with mana value 2 or less
//! from your hand.
//! {2}, {T}: You may copy the exiled card. If you do, you may cast the copy without paying its mana
//! cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IsochronScepter
    .abilities(&[
        when_enters(&sequence(&[
            may_choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[Filter::Types(Types::INSTANT), mana_value_at_most(2)]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_linked(those()),
        ]))
        .imprint(),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&may_cast_copy_free(Players::You, exiled_with_this())),
    ])
    .card();
