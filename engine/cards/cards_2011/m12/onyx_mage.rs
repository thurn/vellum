// Generated from the card store by `just card header`: notes go below the end marker.
//! Onyx Mage {1}{B}
//! Creature — Human Wizard, 2/1
//!
//! {1}{B}: Target creature you control gains deathtouch until end of turn. (Any amount of damage it
//! deals to a creature is enough to destroy it.)
// End of the generated card header.
// Phase draft d31557893963: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnyxMage
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))])
    .card();
