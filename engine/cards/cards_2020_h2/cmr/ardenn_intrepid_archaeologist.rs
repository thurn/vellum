// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardenn, Intrepid Archaeologist {2}{W}
//! Legendary Creature — Kor Scout, 2/2
//!
//! At the beginning of combat on your turn, you may attach any number of Auras and Equipment you
//! control to target permanent or player.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Any number of Auras and Equipment you control".
static YOUR_AURAS_AND_EQUIPMENT: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::ArdennIntrepidArchaeologist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(TargetKind::PermanentOrPlayer, Filter::Any))
            .effect(&sequence(&[
                choose_any_number(
                    you(),
                    YOUR_AURAS_AND_EQUIPMENT,
                    Prompt::new(Purpose::AttachEach),
                ),
                attach(those(), target()),
            ])),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
