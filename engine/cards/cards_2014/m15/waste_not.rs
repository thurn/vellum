// Generated from the card store by `just card header`: notes go below the end marker.
//! Waste Not {1}{B}
//! Enchantment
//!
//! Whenever an opponent discards a creature card, create a 2/2 black Zombie creature token.
//! Whenever an opponent discards a land card, add {B}{B}.
//! Whenever an opponent discards a noncreature, nonland card, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(creature()),
)
.whose(each_opponent());
static TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(land()),
)
.whose(each_opponent());
static TRIGGER_2: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::All(&[noncreature(), nonland()])),
)
.whose(each_opponent());

pub static CARD: CardDef = Printed::WasteNot
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::triggered(&TRIGGER_1).effect(&add_mana_of_kind(
            you(),
            ManaColor::Black,
            Amount::Fixed(2),
        )),
        Ability::triggered(&TRIGGER_2).effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
static ZOMBIE: CardDef = Token::ZombieToken.card();
