// Generated from the card store by `just card header`: notes go below the end marker.
//! Rime Transfusion {1}{B}
//! Snow Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1 and has "{S}: This creature can't be blocked this turn except by
//! snow creatures." ({S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimeTransfusion
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1), Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::mana(mana("{S}"))).effect(&change_rule(
            &blocked_by(
                this(),
                BlockedBy::OnlyMatching(&Filter::All(&[
                    creature(),
                    Filter::Supertypes(Supertypes::SNOW),
                ])),
            ),
            Duration::EndOfTurn,
        )),
    ])
    .card();
