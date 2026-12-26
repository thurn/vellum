// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarm Shambler {G}
//! Creature — Fungus Beast, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! Whenever a creature you control with a +1/+1 counter on it becomes the target of a spell an
//! opponent controls, create a 1/1 green Insect creature token.
//! {1}, {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const TARGETED: Trigger = Trigger::of(
    TriggerEvent::BecomesTargetOfSpell,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
)
.whose(Players::EachOpponent);

static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::SwarmShambler
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&TARGETED).effect(&create_tokens(you(), &INSECT, 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&INSECT]);
