// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunforger {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +4/+0.
//! {R}{W}, Unattach this Equipment: Search your library for a red or white instant card with mana
//! value 4 or less and cast that card without paying its mana cost. Then shuffle.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sunforger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 0)],
        }),
        Ability::activated(Cost::of(
            mana("{R}{W}"),
            &[CostPart::This(CostAction::Unattach)],
        ))
        .effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::WHITE)]),
                    Filter::Types(Types::INSTANT),
                    mana_value_at_most(4),
                ]),
                Found::KeepWithoutShuffle,
            ),
            may_cast_free(you(), those()),
            shuffle(you()),
        ])),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
