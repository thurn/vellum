// Generated from the card store by `just card header`: notes go below the end marker.
//! Daxos the Returned {1}{W}{B}
//! Legendary Creature — Zombie Soldier, 2/2
//!
//! Whenever you cast an enchantment spell, you get an experience counter.
//! {1}{W}{B}: Create a white and black Spirit enchantment creature token. It has "This creature's
//! power and toughness are each equal to the number of experience counters you have."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXPERIENCE: Amount = Amount::PlayerCounters(Players::You, CounterKind::Experience);
static SPIRIT: CardDef = Token::SpiritToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&EXPERIENCE, &EXPERIENCE)],
    })])
    .card();

pub static CARD: CardDef = Printed::DaxosTheReturned
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
        Ability::activated(Cost::mana(mana("{1}{W}{B}"))).effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
