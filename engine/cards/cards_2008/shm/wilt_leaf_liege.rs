// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilt-Leaf Liege {1}{G/W}{G/W}{G/W}
//! Creature — Elf Knight, 4/4
//!
//! ({G/W} can be paid with either {G} or {W}.)
//! Other green creatures you control get +1/+1.
//! Other white creatures you control get +1/+1.
//! If a spell or ability an opponent controls causes you to discard this card, put it onto the
//! battlefield instead of putting it into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WiltLeafLiege
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Colors(Colors::GREEN),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Colors(Colors::WHITE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::discarded_onto_battlefield(),
    ])
    .card();
