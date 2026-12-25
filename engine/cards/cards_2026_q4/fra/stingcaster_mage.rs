// Generated from the card store by `just card header`: notes go below the end marker.
//! Stingcaster Mage {1}{R}
//! Creature — Human Wizard, 2/1
//!
//! Haste
//! When this creature enters, target instant or sorcery card in your graveyard gains flashback
//! until end of turn. The flashback cost is equal to its mana cost. (You may cast that card from
//! your graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (unread c9717940d40b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingcasterMage
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&gain_flashback(target()))])
    .card();
