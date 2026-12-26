// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderous Orator {1}{W}
//! Creature — Kor Wizard, 2/2
//!
//! Vigilance
//! Whenever this creature attacks, it gains flying until end of turn if you control a creature with
//! flying. The same is true for first strike, double strike, deathtouch, indestructible, lifelink,
//! menace, and trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "[This creature] gains [keyword] until end of turn if you control a creature with
/// [keyword]." A macro, since each keyword needs statics of its own.
macro_rules! if_controlled {
    ($keyword:ident) => {
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::Keywords(Keywords::$keyword),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &const {
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::$keyword)],
                    Duration::EndOfTurn,
                )
            },
        )
    };
}

pub static CARD: CardDef = Printed::ThunderousOrator
    .keywords(Keywords::VIGILANCE)
    .abilities(&[whenever_attacks(&sequence(&[
        if_controlled!(FLYING),
        if_controlled!(FIRST_STRIKE),
        if_controlled!(DOUBLE_STRIKE),
        if_controlled!(DEATHTOUCH),
        if_controlled!(INDESTRUCTIBLE),
        if_controlled!(LIFELINK),
        if_controlled!(MENACE),
        if_controlled!(TRAMPLE),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
