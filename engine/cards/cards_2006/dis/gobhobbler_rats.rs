// Generated from the card store by `just card header`: notes go below the end marker.
//! Gobhobbler Rats {B}{R}
//! Creature — Rat, 2/2
//!
//! Hellbent — As long as you have no cards in hand, this creature gets +1/+0 and has "{B}:
//! Regenerate this creature." (The next time it would be destroyed this turn, instead tap it,
//! remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 2e23acce0573, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GobhobblerRats
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::ModifyPt(1, 0), Modification::grant(0)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Hellbent")])
    .grants(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
