// Generated from the card store by `just card header`: notes go below the end marker.
//! Warden of the First Tree {G}
//! Creature — Human, 1/1
//!
//! {1}{W/B}: This creature becomes a Human Warrior with base power and toughness 3/3.
//! {2}{W/B}{W/B}: If this creature is a Warrior, it becomes a Human Spirit Warrior with trample and
//! lifelink.
//! {3}{W/B}{W/B}{W/B}: If this creature is a Spirit, put five +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardenOfTheFirstTree
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W/B}"))).effect(&modify(
            this(),
            &[
                Modification::SetSubtype(Subtype::Human),
                Modification::AddSubtype(Subtype::Warrior),
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            ],
            Duration::Indefinite,
        )),
        Ability::activated(Cost::mana(mana("{2}{W/B}{W/B}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Warrior)),
            &modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Human),
                    Modification::AddSubtype(Subtype::Spirit),
                    Modification::AddSubtype(Subtype::Warrior),
                    Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::LIFELINK)),
                ],
                Duration::Indefinite,
            ),
        )),
        Ability::activated(Cost::mana(mana("{3}{W/B}{W/B}{W/B}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Spirit)),
            &add_counters(this(), CounterKind::PlusOne, 5),
        )),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
