// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Shadowspear {B}
//! Creature — Human Warrior, 1/1
//!
//! Whenever this creature attacks, each opponent loses 1 life.
//! Dash {1}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft b21e93dd367c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduShadowspear
    .abilities(&[
        whenever_attacks(&lose_life(each_opponent(), 1)),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{1}{B}"))])
    .card();
