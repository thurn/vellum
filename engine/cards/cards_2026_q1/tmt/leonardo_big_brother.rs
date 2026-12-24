// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonardo, Big Brother {2}{W}
//! Legendary Creature — Mutant Ninja Turtle, 1/3
//!
//! Sneak {W} (You may cast this spell for {W} if you also return an unblocked attacker you control
//! to hand during the declare blockers step. He enters tapped and attacking.)
//! Leonardo gets +1/+0 for each other creature you control.
// End of the generated card header.
// Provisional (unread a70ad17b5a85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeonardoBigBrother
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{W}"))])
    .card();
