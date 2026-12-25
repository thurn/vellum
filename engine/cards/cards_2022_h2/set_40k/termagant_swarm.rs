// Generated from the card store by `just card header`: notes go below the end marker.
//! Termagant Swarm {X}{G}
//! Creature — Tyranid, 0/0
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Death Frenzy — When this creature dies, create a number of 1/1 green Tyranid creature tokens
//! equal to this creature's power.
// End of the generated card header.
// Provisional (unread 57c859375eaa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Termagant Swarm
static TYRANID: CardDef = Token::TyranidTokenG11.card();

pub static CARD: CardDef = Printed::TermagantSwarm
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &TYRANID,
            Amount::Power(Objects::This),
            Arrival::NONE,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(2, "Death Frenzy")])
    .card()
    .creating(&[&TYRANID]);
