// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Miser {4}{B}
//! Creature — Zombie Wizard, 4/4
//!
//! Whenever you discard a creature card, create a 2/2 black Zombie creature token.
//! Whenever you discard a land card, add {B}{B}.
//! Whenever you discard a noncreature, nonland card, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_DISCARD: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(creature()),
)
.whose(Players::You);
static LAND_DISCARD: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(land()),
)
.whose(Players::You);
static OTHER_DISCARD: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::All(&[noncreature(), nonland()])),
)
.whose(Players::You);
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::BoneMiser
    .abilities(&[
        Ability::triggered(&CREATURE_DISCARD).effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::triggered(&LAND_DISCARD).effect(&add_mana_of_kind(
            you(),
            ManaColor::Black,
            Amount::Fixed(2),
        )),
        Ability::triggered(&OTHER_DISCARD).effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
