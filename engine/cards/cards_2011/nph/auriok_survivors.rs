// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Survivors {5}{W}
//! Creature — Human Soldier, 4/6
//!
//! When this creature enters, you may return target Equipment card from your graveyard to the
//! battlefield. If you do, you may attach it to this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokSurvivors
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            may(you(), &return_to_battlefield(target())),
            if_then(Condition::Did, &may(you(), &attach(those(), this()))),
        ]))])
    .card();
