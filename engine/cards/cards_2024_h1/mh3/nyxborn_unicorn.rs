// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxborn Unicorn {1}{W}
//! Enchantment Creature — Unicorn, 2/2
//!
//! Bestow {3}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! Enchanted creature gets +2/+2 and has mentor.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNICORN: Face = Printed::NyxbornUnicorn
    .casting(&[CastingOption::bestow(mana("{3}{W}"))])
    .abilities(&[
        Ability::mentor(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::mentor()]);

pub static CARD: CardDef = card(Card::NyxbornUnicorn, &[UNICORN, UNICORN.bestowed()]);
