// Generated from the card store by `just card header`: notes go below the end marker.
//! Caduceus, Staff of Hermes {2}{W}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has lifelink.
//! As long as you have 30 or more life, equipped creature gets +5/+5 and has indestructible and
//! "Prevent all damage that would be dealt to this creature."
//! Equip {W}{W}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

const THIRTY_OR_MORE_LIFE: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::AtLeast,
    Amount::Fixed(30),
);

pub static CARD: CardDef = Printed::CaduceusStaffOfHermes
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(THIRTY_OR_MORE_LIFE),
            modifications: &[
                Modification::ModifyPt(5, 5),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{W}{W}")),
    ])
    .grants(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            to: Some(Recipients::Permanents(Objects::This)),
            ..DamageMatch::ANY
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
