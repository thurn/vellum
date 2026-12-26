// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Truth and Justice {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from white and from blue.
//! Whenever equipped creature deals combat damage to a player, put a +1/+1 counter on a creature
//! you control, then proliferate. (Choose any number of permanents and/or players, then give each
//! another counter of each kind already there.)
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SwordOfTruthAndJustice
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::WHITE)),
                Modification::AddProtection(Protection::Colors(Colors::BLUE)),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                add_counters(those(), CounterKind::PlusOne, 1),
            ]),
            Effect::Proliferate,
        ])),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
