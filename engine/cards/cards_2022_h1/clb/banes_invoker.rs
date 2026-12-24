// Generated from the card store by `just card header`: notes go below the end marker.
//! Bane's Invoker {1}{W}
//! Creature — Human Cleric, 2/2
//!
//! Wind Walk — {8}: Up to two target creatures each get +2/+2 and gain flying until end of turn.
// End of the generated card header.
// Provisional (unread a2a4382a0eec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanesInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{8}")))
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Wind Walk")])
    .card();
