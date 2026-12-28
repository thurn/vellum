// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain of Acid {3}{G}
//! Sorcery
//!
//! Destroy target noncreature permanent. Then that permanent's controller may copy this spell and
//! may choose a new target for that copy.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainOfAcid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::CREATURE,
        ))))
        .effect(&sequence(&[
            destroy(target()),
            may(
                its_controller(),
                &copy_spell_for(its_controller(), Objects::This),
            ),
        ]))])
    .card();
