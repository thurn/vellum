// Generated from the card store by `just card header`: notes go below the end marker.
//! Granite Witness {2}{W}{U}
//! Artifact Creature — Gargoyle Detective, 3/2
//!
//! Flying, vigilance
//! Disguise {W/U}{W/U} (You may cast this card face down for {3} as a 2/2 creature with ward {2}.
//! Turn it face up any time for its disguise cost.)
//! When this creature is turned face up, you may tap or untap target creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraniteWitness
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &if_else(
                Condition::Is(target(), Filter::Tapped),
                &Effect::Untap(target()),
                &Effect::Tap(target()),
            ),
        ))])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{W/U}{W/U}")))])
    .card();
