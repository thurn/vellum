// Generated from the card store by `just card header`: notes go below the end marker.
//! Bringer of the White Dawn {7}{W}{W}
//! Creature — Bringer, 5/5
//!
//! You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
//! Trample
//! At the beginning of your upkeep, you may return target artifact card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Phase draft c160b16ef78e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BringerOfTheWhiteDawn
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &return_to_battlefield(target()))),
    ])
    .casting(&[CastingOption::alternative(mana("{W}{U}{B}{R}{G}"), &[])])
    .card();
