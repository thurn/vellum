// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribble Cluster {2}{W}
//! Creature — Tribble, 1/1
//!
//! At the beginning of combat on your turn, put a +1/+1 counter on this creature.
//! When this creature dies, create X 1/1 white Tribble creature tokens with "This token can't
//! block," where X is this creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static TRIBBLE: CardDef = unprinted_token(
    "Tribble Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Tribble]),
    Colors::WHITE,
    Some((1, 1)),
)
.abilities(&[Ability::rule_change(&RuleChange {
    players: Players::You,
    what: Governed::Block(Objects::This),
    when: When::Never,
})])
.card();

pub static CARD: CardDef = Printed::TribbleCluster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &TRIBBLE,
                Amount::Power(Objects::This),
                Arrival::NONE,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&TRIBBLE]);
