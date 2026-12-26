// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpine Houndmaster {R}{W}
//! Creature — Human Warrior, 2/2
//!
//! When this creature enters, you may search your library for a card named Alpine Watchdog and/or a
//! card named Igneous Cur, reveal them, put them into your hand, then shuffle.
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of other
//! attacking creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlpineHoundmaster
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::Search {
                player: you(),
                filter: Filter::AnyOf(&[
                    Filter::Named("Alpine Watchdog"),
                    Filter::Named("Igneous Cur"),
                ]),
                count: Amount::Fixed(2),
                found: Found::RevealOneOfEachToHand,
            },
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ])))),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
