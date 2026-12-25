// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral's Staticaster {2}{U}{R}
//! Creature — Lizard Wizard, 3/3
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Whenever this creature attacks, if you control a Ral planeswalker, this creature gets +1/+0 for
//! each card in your hand until end of turn.
// End of the generated card header.
// Provisional (unread 687d957403fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RalsStaticaster
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Ral),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
