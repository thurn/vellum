// Generated from the card store by `just card header`: notes go below the end marker.
//! Prototype Portal {4}
//! Artifact
//!
//! Imprint — When this artifact enters, you may exile an artifact card from your hand.
//! {X}, {T}: Create a token that's a copy of the exiled card. X is the mana value of that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrototypePortal
    .abilities(&[
        when_enters(&sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::ARTIFACT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_linked(those()),
        ]))
        .imprint(),
        Ability::activated(Cost::of_parts(&[
            CostPart::GenericMana(&Amount::ManaValue(exiled_with_this())),
            CostPart::TAP,
        ]))
        .effect(&create_copy(you(), exiled_with_this())),
    ])
    .card();
