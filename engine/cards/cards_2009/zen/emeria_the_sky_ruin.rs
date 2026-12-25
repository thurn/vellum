// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeria, the Sky Ruin
//! Land
//!
//! This land enters tapped.
//! At the beginning of your upkeep, if you control seven or more Plains, you may return target
//! creature card from your graveyard to the battlefield.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 026dec5ba79b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmeriaTheSkyRuin
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &return_to_battlefield(target()))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();
