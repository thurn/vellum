// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramblefort Fink {1}{G}
//! Creature — Ouphe, 2/2
//!
//! {8}: This creature has base power and toughness 10/10 until end of turn. Activate only if you
//! control an Oko planeswalker.
// End of the generated card header.
// Provisional (unread b96fe80380ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BramblefortFink
    .abilities(&[Ability::activated(Cost::mana(mana("{8}")))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Subtype(Subtype::Oko),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&modify(
            this(),
            &[Modification::SetBasePt(
                &Amount::Fixed(10),
                &Amount::Fixed(10),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
