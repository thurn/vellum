// Generated from the card store by `just card header`: notes go below the end marker.
//! Keymaster Rogue {3}{U}
//! Creature — Human Rogue, 3/2
//!
//! This creature can't be blocked.
//! When this creature enters, return a creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 4de2520775f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeymasterRogue
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        when_enters(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
