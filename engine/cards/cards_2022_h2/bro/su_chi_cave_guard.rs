// Generated from the card store by `just card header`: notes go below the end marker.
//! Su-Chi Cave Guard {8}
//! Artifact Creature — Construct, 8/8
//!
//! Vigilance
//! Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {4}.)
//! When this creature dies, add eight {C}. Until end of turn, you don't lose this mana as steps and
//! phases end.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuChiCaveGuard
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{4}"))),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Mana(ManaGain::Kept {
            player: Players::You,
            color: ManaColor::Colorless,
            amount: Amount::Fixed(8),
            until: Duration::EndOfTurn,
        })),
    ])
    .card();
