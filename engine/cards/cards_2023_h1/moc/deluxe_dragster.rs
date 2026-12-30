// Generated from the card store by `just card header`: notes go below the end marker.
//! Deluxe Dragster {4}{U}
//! Artifact — Vehicle, 4/3
//!
//! This Vehicle can't be blocked except by Vehicles.
//! Whenever this Vehicle deals combat damage to a player, you may cast target instant or sorcery
//! card from that player's graveyard without paying its mana cost. If that spell would be put into
//! a graveyard, exile it instead.
//! Crew 2
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeluxeDragster
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Vehicle)),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::graveyard_card(instant_or_sorcery()).that_player_controls())
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::FREE.exiled_instead() },
            )),
        Ability::crew(2),
    ])
    .card();
