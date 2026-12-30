// Generated from the card store by `just card header`: notes go below the end marker.
//! Clandestine Meddler {2}{B}
//! Creature — Vampire Rogue, 3/2
//!
//! When this creature enters, suspect up to one other target creature you control. (A suspected
//! creature has menace and can't block.)
//! Whenever one or more suspected creatures you control attack, surveil 1. (Look at the top card of
//! your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClandestineMeddler
    .abilities(&[
        when_enters(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Suspect(target()),
        )))
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::All(&[creature(), yours()]))
                .other(),
        ),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[Filter::Suspected, creature()]),
            Declared::ANY,
        ))
        .effect(&surveil(you(), 1)),
    ])
    .card();
