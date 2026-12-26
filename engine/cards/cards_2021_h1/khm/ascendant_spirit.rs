// Generated from the card store by `just card header`: notes go below the end marker.
//! Ascendant Spirit {U}
//! Snow Creature — Spirit, 1/1
//!
//! {S}{S}: This creature becomes a Spirit Warrior with base power and toughness 2/3.
//! {S}{S}{S}: If this creature is a Warrior, put a flying counter on it and it becomes a Spirit
//! Warrior Angel with base power and toughness 4/4.
//! {S}{S}{S}{S}: If this creature is an Angel, put two +1/+1 counters on it and it gains "Whenever
//! this creature deals combat damage to a player, draw a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AscendantSpirit
    .abilities(&[
        Ability::activated(Cost::mana(mana("{S}{S}"))).effect(&modify(
            this(),
            &[
                Modification::SetSubtype(Subtype::Spirit),
                Modification::AddSubtype(Subtype::Warrior),
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
            ],
            Duration::Indefinite,
        )),
        Ability::activated(Cost::mana(mana("{S}{S}{S}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Warrior)),
            &sequence(&[
                add_counters(this(), CounterKind::Flying, 1),
                modify(
                    this(),
                    &[
                        Modification::SetSubtype(Subtype::Spirit),
                        Modification::AddSubtype(Subtype::Warrior),
                        Modification::AddSubtype(Subtype::Angel),
                        Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    ],
                    Duration::Indefinite,
                ),
            ]),
        )),
        Ability::activated(Cost::mana(mana("{S}{S}{S}{S}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Angel)),
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 2),
                modify(this(), &[Modification::grant(0)], Duration::Indefinite),
            ]),
        )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
