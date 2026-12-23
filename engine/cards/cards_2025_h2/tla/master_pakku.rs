// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Pakku {1}{U}
//! Legendary Creature — Human Advisor Ally, 1/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever Master Pakku becomes tapped, target player mills X cards, where X is the number of
//! Lesson cards in your graveyard. (They put the top X cards of their library into their
//! graveyard.)
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterPakku
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Lesson),
                )),
            }),
    ])
    .card();
