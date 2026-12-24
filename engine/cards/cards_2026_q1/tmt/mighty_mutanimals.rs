// Generated from the card store by `just card header`: notes go below the end marker.
//! Mighty Mutanimals {2}{W}{W}
//! Creature — Mutant Rebel, 2/1
//!
//! When this creature enters, create a 2/2 red Mutant creature token.
//! Alliance — Whenever another creature you control enters, put a +1/+1 counter on target creature
//! you control.
// End of the generated card header.
// Provisional (unread 36d5c51e70a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mighty Mutanimals
static MUTANT: CardDef = Token::MutantToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MightyMutanimals
    .abilities(&[
        when_enters(&create_tokens(you(), &MUTANT, 1)),
        Ability::triggered(&TRIGGER_1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Alliance")])
    .card()
    .creating(&[&MUTANT]);
