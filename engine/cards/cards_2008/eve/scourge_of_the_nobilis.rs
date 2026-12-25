// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of the Nobilis {2}{R/W}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is red, it gets +1/+1 and has "{R/W}: This creature gets +1/+0
//! until end of turn."
//! As long as enchanted creature is white, it gets +1/+1 and has lifelink. (Damage dealt by the
//! creature also causes its controller to gain that much life.)
// End of the generated card header.
// Provisional (unread 2e8b158a3140, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeOfTheNobilis
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::RED),
            )),
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::WHITE),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::mana(mana("{R/W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
