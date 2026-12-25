// Generated from the card store by `just card header`: notes go below the end marker.
//! Indoctrination Attendant {3}{W}
//! Creature — Phyrexian Cleric, 3/4
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When this creature enters, you may return another permanent you control to its owner's hand. If
//! you do, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and "This
//! token can't block."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Indoctrination Attendant
static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::IndoctrinationAttendant
    .abilities(&[
        Ability::toxic(1),
        when_enters(&sequence(&[
            sequence(&[
                may_choose(
                    you(),
                    Objects::Other(&permanents(Filter::Whose(&Players::You))),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
            if_then(Condition::Did, &create_tokens(you(), &PHYREXIAN_MITE, 1)),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
