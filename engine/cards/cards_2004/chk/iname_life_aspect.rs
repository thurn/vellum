// Generated from the card store by `just card header`: notes go below the end marker.
//! Iname, Life Aspect {4}{G}{G}
//! Legendary Creature — Spirit, 4/4
//!
//! When Iname dies, you may exile it. If you do, return any number of target Spirit cards from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InameLifeAspect
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
            if_then(Condition::Did, &return_to_hand(target())),
        ]))])
    .card();
