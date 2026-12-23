// Generated from the card store by `just card header`: notes go below the end marker.
//! Beatrix, Loyal General {4}{W}{W}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! At the beginning of combat on your turn, you may attach any number of Equipment you control to
//! target creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Any number of Equipment you control".
static YOUR_EQUIPMENT: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::BeatrixLoyalGeneral
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                choose_any_number(you(), YOUR_EQUIPMENT, Prompt::new(Purpose::AttachEach)),
                attach(those(), target()),
            ])),
    ])
    .card();
