// Generated from the card store by `just card header`: notes go below the end marker.
//! Figure of Destiny {R/W}
//! Creature — Kithkin, 1/1
//!
//! {R/W}: This creature becomes a Kithkin Spirit with base power and toughness 2/2.
//! {R/W}{R/W}{R/W}: If this creature is a Spirit, it becomes a Kithkin Spirit Warrior with base
//! power and toughness 4/4.
//! {R/W}{R/W}{R/W}{R/W}{R/W}{R/W}: If this creature is a Warrior, it becomes a Kithkin Spirit
//! Warrior Avatar with base power and toughness 8/8, flying, and first strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FigureOfDestiny
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R/W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::AddTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Kithkin),
                Modification::AddSubtype(Subtype::Spirit),
            ],
            Duration::Indefinite,
        )),
        Ability::activated(Cost::mana(mana("{R/W}{R/W}{R/W}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Spirit)),
            &modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Kithkin),
                    Modification::AddSubtype(Subtype::Spirit),
                    Modification::AddSubtype(Subtype::Warrior),
                ],
                Duration::Indefinite,
            ),
        )),
        Ability::activated(Cost::mana(mana("{R/W}{R/W}{R/W}{R/W}{R/W}{R/W}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Warrior)),
            &modify(
                this(),
                &[
                    Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
                    Modification::SetSubtype(Subtype::Kithkin),
                    Modification::AddSubtype(Subtype::Spirit),
                    Modification::AddSubtype(Subtype::Warrior),
                    Modification::AddSubtype(Subtype::Avatar),
                    Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(8)),
                ],
                Duration::Indefinite,
            ),
        )),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
