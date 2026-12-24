// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalked Researcher {1}{U}
//! Creature — Human Wizard, 3/3
//!
//! Defender
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this
//! creature can attack this turn as though it didn't have defender.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::StalkedResearcher
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&EERIE).effect(&Effect::ChangeRule {
        rule: &attack_despite_defender(Objects::This),
        duration: Duration::EndOfTurn,
    })])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();
