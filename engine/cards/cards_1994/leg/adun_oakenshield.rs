// Generated from the card store by `just card header`: notes go below the end marker.
//! Adun Oakenshield {B}{R}{G}
//! Legendary Creature — Human Knight, 1/2
//!
//! {B}{R}{G}, {T}: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 9e048d9e2c8a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdunOakenshield
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{R}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
