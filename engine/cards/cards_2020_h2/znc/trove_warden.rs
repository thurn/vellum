// Generated from the card store by `just card header`: notes go below the end marker.
//! Trove Warden {2}{W}{W}
//! Creature — Cat Beast, 3/4
//!
//! Vigilance
//! Landfall — Whenever a land you control enters, exile target permanent card with mana value 3 or
//! less from your graveyard.
//! When this creature dies, put each permanent card exiled with it onto the battlefield under the
//! control of that card's owner.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::TroveWarden
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&LAND_ENTERS)
            .landfall()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    yours(),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&onto_battlefield(matching(
            &exiled_with_this(),
            Filter::Types(Types::PERMANENT),
        )))),
    ])
    .card();
