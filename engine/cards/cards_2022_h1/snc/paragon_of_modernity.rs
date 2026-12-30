// Generated from the card store by `just card header`: notes go below the end marker.
//! Paragon of Modernity {4}
//! Artifact Creature — Angel Warrior, 2/2
//!
//! Flying
//! {3}: This creature gets +1/+1 until end of turn. If exactly three colors of mana were spent to
//! activate this ability, put a +1/+1 counter on it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParagonOfModernity
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[])).effect(&if_else(
            Condition::Compare(
                Amount::Paid(PaidAmount::ActivationColorsSpent),
                Comparison::Equal,
                Amount::Fixed(3),
            ),
            &add_counters(this(), CounterKind::PlusOne, 1),
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Paragon of Modernity spends three different colors")
                .battlefield(
                    P0,
                    &[
                        Card::ParagonOfModernity,
                        Card::Forest,
                        Card::Island,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    ME.activates(Card::ParagonOfModernity, 0),
                    Resolve,
                    ME.pt(Card::ParagonOfModernity, 3, 3),
                ]),
        ];
}
