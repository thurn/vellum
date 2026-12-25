// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline Axe {4}
//! Artifact — Equipment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! Equipped creature gets +1/+1 and has double strike and trample.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEGIN_ON_BATTLEFIELD: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::LeylineAxe
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE)),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
