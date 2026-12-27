// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Arcanist {3}{U}
//! Creature — Human Wizard, 1/1
//!
//! When this creature enters, you may exile an instant card from your hand.
//! {X}, {T}: Copy the exiled card. You may cast the copy without paying its mana cost. X is the
//! mana value of the exiled card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteArcanist
    .abilities(&[
        when_enters(&sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::INSTANT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_linked(those()),
        ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::GenericMana(&Amount::ManaValue(exiled_with_this())),
            CostPart::TAP,
        ]))
        // Each exiled card is copied where the first ability exiled several (see CR 607.3).
        .effect(&may_cast_any_number_of_copies(
            you(),
            exiled_with_this(),
            &CastTerms::FREE,
        )),
    ])
    .card();
