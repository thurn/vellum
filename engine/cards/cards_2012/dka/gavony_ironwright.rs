// Generated from the card store by `just card header`: notes go below the end marker.
//! Gavony Ironwright {2}{W}
//! Creature — Human Soldier, 1/4
//!
//! Fateful hour — As long as you have 5 or less life, other creatures you control get +1/+4.
// End of the generated card header.
// Provisional (unread f2ea539e8286, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GavonyIronwright
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: Some(Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtMost,
            Amount::Fixed(5),
        )),
        modifications: &[Modification::ModifyPt(1, 4)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Fateful hour")])
    .card();
