// Generated from the card store by `just card header`: notes go below the end marker.
//! Bane's Invoker {1}{W}
//! Creature — Human Cleric, 2/2
//!
//! Wind Walk — {8}: Up to two target creatures each get +2/+2 and gain flying until end of turn.
// End of the generated card header.
// Phase draft a2a4382a0eec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
