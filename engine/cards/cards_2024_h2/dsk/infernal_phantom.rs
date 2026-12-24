// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Phantom {3}{R}
//! Creature — Spirit, 2/3
//!
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this
//! creature gets +2/+0 until end of turn.
//! When this creature dies, it deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::InfernalPhantom
    .abilities(&[
        Ability::triggered(&EERIE).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();
