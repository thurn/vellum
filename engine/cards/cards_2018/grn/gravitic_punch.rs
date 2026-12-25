// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravitic Punch {3}{R}
//! Sorcery
//!
//! Target creature you control deals damage equal to its power to target player.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Provisional (unread 9fe2e13eb7d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraviticPunch
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::player(),
        ])
        .effect(&damage_from(
            target(),
            &Recipients::Players(nth_target_player(1)),
            Amount::Power(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();
