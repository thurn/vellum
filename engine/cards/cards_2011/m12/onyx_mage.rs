// Generated from the card store by `just card header`: notes go below the end marker.
//! Onyx Mage {1}{B}
//! Creature — Human Wizard, 2/1
//!
//! {1}{B}: Target creature you control gains deathtouch until end of turn. (Any amount of damage it
//! deals to a creature is enough to destroy it.)
// End of the generated card header.
// Provisional (unread d31557893963, rulings, ui): `just set debt` says what is left to settle.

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
