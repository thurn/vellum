// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Infinity {1}{U}{B}
//! Enchantment Creature — Nightmare, 2/2
//!
//! Flying, lifelink
//! This creature can't block.
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, you may
//! return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::FearOfInfinity
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&EERIE)
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .flavor_words(&[FlavorWord::new(1, "Eerie")])
    .card();
