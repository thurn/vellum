// Generated from the card store by `just card header`: notes go below the end marker.
//! Somberwald Alpha {3}{G}
//! Creature — Wolf, 3/2
//!
//! Whenever a creature you control becomes blocked, it gets +1/+1 until end of turn.
//! {1}{G}: Target creature you control gains trample until end of turn. (It can deal excess combat
//! damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread 2cfe4122b828, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SomberwaldAlpha
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&modify(
            that_card(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
