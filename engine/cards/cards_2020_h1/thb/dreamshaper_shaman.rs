// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamshaper Shaman {5}{R}
//! Enchantment Creature — Minotaur Shaman, 5/4
//!
//! At the beginning of your end step, you may pay {2}{R} and sacrifice a nonland permanent. If you
//! do, reveal cards from the top of your library until you reveal a nonland permanent card. Put
//! that card onto the battlefield and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND_PERMANENT: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    nonland(),
]);

pub static CARD: CardDef = Printed::DreamshaperShaman
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(mana("{2}{R}"), &[CostPart::sacrifice(nonland())]),
            ),
            if_then(
                if_you_do(),
                &reveal_until_then(
                    you(),
                    NONLAND_PERMANENT,
                    &Revealed {
                        found: PutTo::Battlefield { tapped: false },
                        rest: LibraryRest::Bottom(LibraryOrder::Random),
                        matches: 1,
                    },
                ),
            ),
        ])),
    ])
    .card();
