// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline of the Meek {2}{W}{W}
//! Enchantment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! Creature tokens get +1/+1.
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

pub static CARD: CardDef = Printed::LeylineOfTheMeek
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Token])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
