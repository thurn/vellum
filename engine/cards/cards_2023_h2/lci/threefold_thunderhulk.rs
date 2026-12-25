// Generated from the card store by `just card header`: notes go below the end marker.
//! Threefold Thunderhulk {7}
//! Artifact Creature — Gnome, 0/0
//!
//! This creature enters with three +1/+1 counters on it.
//! Whenever this creature enters or attacks, create a number of 1/1 colorless Gnome artifact
//! creature tokens equal to its power.
//! {2}, Sacrifice another artifact: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Threefold Thunderhulk
static GNOME: CardDef = Token::GnomeToken.card();
static PAIRED_EFFECT_1: Effect =
    create_tokens_arriving(you(), &GNOME, Amount::Power(Objects::This), Arrival::NONE);

pub static CARD: CardDef = Printed::ThreefoldThunderhulk
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        when_enters(&PAIRED_EFFECT_1),
        whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&GNOME]);
