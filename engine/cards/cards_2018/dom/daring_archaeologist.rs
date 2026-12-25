// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Archaeologist {3}{W}
//! Creature — Human Artificer, 3/3
//!
//! When this creature enters, you may return target artifact card from your graveyard to your hand.
//! Whenever you cast a historic spell, put a +1/+1 counter on this creature. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 07f32f212d18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DaringArchaeologist
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                ))
                .effect(&may(you(), &return_to_hand(target()))),
            Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
