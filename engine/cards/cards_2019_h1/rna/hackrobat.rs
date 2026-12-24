// Generated from the card store by `just card header`: notes go below the end marker.
//! Hackrobat {1}{B}{R}
//! Creature — Human Rogue, 2/3
//!
//! Spectacle {B}{R} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
//! {B}: This creature gains deathtouch until end of turn.
//! {R}: This creature gets +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 1c902ae34ae8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hackrobat
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Spectacle, mana("{B}{R}"))])
    .card();
