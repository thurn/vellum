// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolved Sleeper {B}
//! Creature — Human, 1/1
//!
//! {B}: This creature becomes a Human Cleric with base power and toughness 2/2.
//! {1}{B}: If this creature is a Cleric, put a deathtouch counter on it and it becomes a Phyrexian
//! Human Cleric with base power and toughness 3/3.
//! {1}{B}{B}: If this creature is a Phyrexian, put a +1/+1 counter on it, then you draw a card and
//! you lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvolvedSleeper
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[
                Modification::SetSubtype(Subtype::Human),
                Modification::AddSubtype(Subtype::Cleric),
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            ],
            Duration::Indefinite,
        )),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Cleric)),
            &sequence(&[
                add_counters(this(), CounterKind::Deathtouch, 1),
                modify(
                    this(),
                    &[
                        Modification::SetSubtype(Subtype::Phyrexian),
                        Modification::AddSubtype(Subtype::Human),
                        Modification::AddSubtype(Subtype::Cleric),
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    ],
                    Duration::Indefinite,
                ),
            ]),
        )),
        Ability::activated(Cost::mana(mana("{1}{B}{B}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Phyrexian)),
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                draw(you(), 1),
                lose_life(you(), 1),
            ]),
        )),
    ])
    .card();
