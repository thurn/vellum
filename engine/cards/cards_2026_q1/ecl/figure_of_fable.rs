// Generated from the card store by `just card header`: notes go below the end marker.
//! Figure of Fable {G/W}
//! Creature — Kithkin, 1/1
//!
//! {G/W}: This creature becomes a Kithkin Scout with base power and toughness 2/3.
//! {1}{G/W}{G/W}: If this creature is a Scout, it becomes a Kithkin Soldier with base power and
//! toughness 4/5.
//! {3}{G/W}{G/W}{G/W}: If this creature is a Soldier, it becomes a Kithkin Avatar with base power
//! and toughness 7/8 and protection from each of your opponents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FigureOfFable
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G/W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
                Modification::SetSubtype(Subtype::Kithkin),
                Modification::AddSubtype(Subtype::Scout),
            ],
            Duration::Indefinite,
        )),
        Ability::activated(Cost::mana(mana("{G/W}{G/W}{1}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Scout)),
            &modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(5)),
                    Modification::SetSubtype(Subtype::Kithkin),
                    Modification::AddSubtype(Subtype::Soldier),
                ],
                Duration::Indefinite,
            ),
        )),
        Ability::activated(Cost::mana(mana("{G/W}{G/W}{G/W}{3}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Soldier)),
            &modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(8)),
                    Modification::AddProtection(Protection::YOUR_OPPONENTS),
                    Modification::SetSubtype(Subtype::Kithkin),
                    Modification::AddSubtype(Subtype::Avatar),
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
