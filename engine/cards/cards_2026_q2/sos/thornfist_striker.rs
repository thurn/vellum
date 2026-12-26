// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornfist Striker {2}{G}
//! Creature — Elf Druid, 3/3
//!
//! Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {1}.)
//! Infusion — Creatures you control get +1/+0 and have trample as long as you gained life this
//! turn.
// End of the generated card header.
// Provisional (unread 0705f3095581, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornfistStriker
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Infusion")])
    .card();
