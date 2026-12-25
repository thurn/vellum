// Generated from the card store by `just card header`: notes go below the end marker.
//! The Falcon, Airship Restored {2}{B}
//! Legendary Artifact — Vehicle, 4/3
//!
//! Flying
//! Whenever The Falcon deals combat damage to a player, you may sacrifice it. When you do, return
//! target creature card from your graveyard to the battlefield.
//! {4}{B}: Return this card from your graveyard to the battlefield tapped.
//! Crew 2
// End of the generated card header.
// Provisional (unread b7b77352b6ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::TheFalconAirshipRestored
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::activated(Cost::mana(mana("{4}{B}")))
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
        Ability::crew(2),
    ])
    .card();
