// Generated from the card store by `just card header`: notes go below the end marker.
//! Manifestation Sage {G/U}{G/U}{G/U}{G/U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, create a 0/0 green and blue Fractal creature token. Put X +1/+1
//! counters on it, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (unread ce25eaaeec00, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Manifestation Sage
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::ManifestationSage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            create_tokens(you(), &FRACTAL, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&hand_of(&Players::You)),
            },
        ]))])
    .card()
    .creating(&[&FRACTAL]);
