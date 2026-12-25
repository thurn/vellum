// Generated from the card store by `just card header`: notes go below the end marker.
//! Astrid Peth {1}{W}
//! Legendary Creature — Human, 2/2
//!
//! Whenever Astrid Peth enters or attacks, create a Food token.
//! Brand-new Sky — Whenever you sacrifice a Clue or Food, Astrid Peth explores. (Reveal the top
//! card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1
//! counter on this creature, then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 84da41d8fa9e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
static PAIRED_EFFECT_0: Effect = create_tokens(you(), &FOOD, 1);
const TRIGGER_1: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::Subtype(Subtype::Clue),
        Filter::Subtype(Subtype::Food),
    ])),
);

pub static CARD: CardDef = Printed::AstridPeth
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::triggered(&TRIGGER_1).effect(&explore(this())),
    ])
    .flavor_words(&[FlavorWord::new(2, "Brand-new Sky")])
    .card()
    .creating(&[&FOOD]);
