// Generated from the card store by `just card header`: notes go below the end marker.
//! Purestrain Genestealer {2}{G}
//! Creature — Tyranid, 1/1
//!
//! This creature enters with two +1/+1 counters on it.
//! Vanguard Species — Whenever this creature attacks, you may remove a +1/+1 counter from it. If
//! you do, search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (unread b4cabc8f3eca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PurestrainGenestealer
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        whenever_attacks(&sequence(&[
            may(you(), &remove_counters(this(), CounterKind::PlusOne, 1)),
            if_then(
                Condition::Did,
                &search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::OntoBattlefieldTapped,
                ),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .flavor_words(&[FlavorWord::new(1, "Vanguard Species")])
    .card();
