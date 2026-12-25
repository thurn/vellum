// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyx Weaver {1}{B}{G}
//! Enchantment Creature — Spider, 2/3
//!
//! Reach
//! At the beginning of your upkeep, mill two cards. (Put the top two cards of your library into
//! your graveyard.)
//! {1}{B}{G}, Exile this creature: Return target card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 3ae8297b8c83, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyxWeaver
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&mill(you(), 2)),
        Ability::activated(Cost::of(
            mana("{1}{B}{G}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&return_to_hand(target())),
    ])
    .card();
