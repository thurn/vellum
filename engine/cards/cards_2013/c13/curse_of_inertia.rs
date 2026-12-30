// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Inertia {2}{U}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a player attacks enchanted player with one or more creatures, that attacking player may
//! tap or untap target permanent of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A tapped permanent is untapped and an untapped one tapped, since the other choice would do
/// nothing, as declining does.
static TAP_OR_UNTAP: Effect = if_else(
    Condition::Is(target(), Filter::Tapped),
    &Effect::Untap(target()),
    &Effect::Tap(target()),
);

pub static CARD: CardDef = Printed::CurseOfInertia
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::enchanted_player_is_attacked())
            .target(&TargetSpec::permanent(Filter::Any).of_attacking_players_choice())
            .effect(&may(ATTACKING_PLAYER, &TAP_OR_UNTAP)),
    ])
    .card();
