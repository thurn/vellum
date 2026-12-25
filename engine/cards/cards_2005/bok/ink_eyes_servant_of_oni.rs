// Generated from the card store by `just card header`: notes go below the end marker.
//! Ink-Eyes, Servant of Oni {4}{B}{B}
//! Legendary Creature — Rat Ninja, 5/4
//!
//! Ninjutsu {3}{B}{B} ({3}{B}{B}, Return an unblocked attacker you control to hand: Put this card
//! onto the battlefield from your hand tapped and attacking.)
//! Whenever Ink-Eyes deals combat damage to a player, you may put target creature card from that
//! player's graveyard onto the battlefield under your control.
//! {1}{B}: Regenerate Ink-Eyes.
// End of the generated card header.
// Provisional (unread 2046b4d1bd74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::InkEyesServantOfOni
    .abilities(&[
        Ability::ninjutsu(mana("{3}{B}{B}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::GraveyardCard, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&may(
                you(),
                &put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: Some(you()),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            )),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
    ])
    .card();
