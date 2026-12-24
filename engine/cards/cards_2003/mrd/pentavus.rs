// Generated from the card store by `just card header`: notes go below the end marker.
//! Pentavus {7}
//! Artifact Creature — Construct, 0/0
//!
//! This creature enters with five +1/+1 counters on it.
//! {1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Pentavite artifact
//! creature token with flying.
//! {1}, Sacrifice a Pentavite: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 401afbde03be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pentavus
static PENTAVITE: CardDef = Token::PentaviteToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Pentavus
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&create_tokens(you(), &PENTAVITE, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Pentavite))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&PENTAVITE]);
