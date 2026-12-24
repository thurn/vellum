// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Berserker {R}
//! Creature — Human Berserker, 1/1
//!
//! {R}: This creature gets +1/+0 until end of turn.
//! Dash {R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread dcf01fbec663, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningBerserker
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{R}"))])
    .card();
