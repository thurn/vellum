// Generated from the card store by `just card header`: notes go below the end marker.
//! Biblioplex Kraken {4}{U}
//! Creature — Kraken, 4/5
//!
//! When this creature enters, scry 3. (Look at the top three cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! Whenever this creature attacks, you may return another creature you control to its owner's hand.
//! If you do, this creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 477df4c083a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BiblioplexKraken
    .abilities(&[
        when_enters(&scry(you(), 3)),
        whenever_attacks(&sequence(&[
            sequence(&[
                may_choose(
                    you(),
                    Objects::Other(&cards_in(
                        Zone::Battlefield,
                        &you(),
                        Filter::Types(Types::CREATURE),
                    )),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
            if_then(
                Condition::Did,
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(this()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card();
