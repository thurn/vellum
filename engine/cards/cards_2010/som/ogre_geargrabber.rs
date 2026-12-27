// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Geargrabber {4}{R}{R}
//! Creature — Ogre Warrior, 4/4
//!
//! Whenever this creature attacks, gain control of target Equipment an opponent controls until end
//! of turn. Attach it to this creature. When you lose control of that Equipment, unattach it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;
pub static CARD: CardDef = Printed::OgreGeargrabber
    .abilities(&[
        whenever_attacks(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            attach(target(), this()),
            delay_with(1, target()),
        ]))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Ability::triggered(
            &Trigger::control_changes(
                Subject::Carried(Filter::Any),
                Players::EachPlayer,
                Players::You,
            )
            .next(),
        )
        .effect(&Effect::Unattach(carried_object())),
    ])
    .card();
