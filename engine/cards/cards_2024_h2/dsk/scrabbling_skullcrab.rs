// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrabbling Skullcrab {U}
//! Creature — Crab Skeleton, 0/3
//!
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, target
//! player mills two cards. (They put the top two cards of their library into their graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::ScrabblingSkullcrab
    .abilities(&[Ability::triggered(&EERIE)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 2))])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();
