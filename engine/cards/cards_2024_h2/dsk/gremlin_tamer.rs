// Generated from the card store by `just card header`: notes go below the end marker.
//! Gremlin Tamer {W}{U}
//! Creature — Human Scout, 2/2
//!
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, create
//! a 1/1 red Gremlin creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

// Token printings as made by: Gremlin Tamer
static GREMLIN: CardDef = Token::GremlinToken.card();

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::GremlinTamer
    .abilities(&[Ability::triggered(&EERIE).effect(&create_tokens(you(), &GREMLIN, 1))])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card()
    .creating(&[&GREMLIN]);
