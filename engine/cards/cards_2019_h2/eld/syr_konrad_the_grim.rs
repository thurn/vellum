// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Konrad, the Grim {3}{B}{B}
//! Legendary Creature — Human Knight, 5/4
//!
//! Whenever another creature dies, or a creature card is put into a graveyard from anywhere other
//! than the battlefield, or a creature card leaves your graveyard, Syr Konrad deals 1 damage to
//! each opponent.
//! {1}{B}: Each player mills a card. (They each put the top card of their library into their
//! graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

const CREATURE: Filter = Filter::Types(Types::CREATURE);
static LEAVES: Trigger = Trigger::leaves_graveyard(Players::You, CREATURE);
static ARRIVES: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::ALL.without(ZoneSet::BATTLEFIELD),
    Subject::A(CREATURE),
)
.also(&LEAVES);
static DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::Another(CREATURE)).also(&ARRIVES);

pub static CARD: CardDef = Printed::SyrKonradTheGrim
    .abilities(&[
        Ability::triggered(&DIES).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&mill(each_player(), 1)),
    ])
    .card();
