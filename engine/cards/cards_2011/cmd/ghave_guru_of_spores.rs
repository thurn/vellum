// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghave, Guru of Spores {2}{W}{B}{G}
//! Legendary Creature — Fungus Shaman, 0/0
//!
//! Ghave enters with five +1/+1 counters on it.
//! {1}, Remove a +1/+1 counter from a creature you control: Create a 1/1 green Saproling creature
//! token.
//! {1}, Sacrifice a creature: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 83cb009ef796, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ghave, Guru of Spores
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::GhaveGuruOfSpores
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove_counter_from(
                CounterKind::PlusOne,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&create_tokens(you(), &SAPROLING, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
