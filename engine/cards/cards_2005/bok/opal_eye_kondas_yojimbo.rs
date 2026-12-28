// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal-Eye, Konda's Yojimbo {1}{W}{W}
//! Legendary Creature — Fox Samurai, 1/4
//!
//! Defender (This creature can't attack.)
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! {T}: The next time a source of your choice would deal damage this turn, that damage is dealt to
//! Opal-Eye instead.
//! {1}{W}: Prevent the next 1 damage that would be dealt to Opal-Eye this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The damage from the source chosen, to anything.
const ANY_DAMAGE: &DamageMatch = &DamageMatch {
    source: Filter::Any,
    to: None,
    combat: None,
};

pub static CARD: CardDef = Printed::OpalEyeKondasYojimbo
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::bushido(1),
        Ability::activated(Cost::of(mana("{0}"), &[CostPart::TAP])).effect(
            &Effect::ReplaceDamage {
                matching: ANY_DAMAGE,
                rewrite: Rewrite::RedirectNextEvent {
                    to: Recipients::Permanents(Objects::This),
                    choose_source: true,
                },
                duration: Duration::EndOfTurn,
            },
        ),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .effect(&prevent_next_damage(Recipients::Permanents(this()), 1)),
    ])
    .card();
