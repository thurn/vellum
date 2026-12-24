// Generated from the card store by `just card header`: notes go below the end marker.
//! Charforger {1}{B}{R}
//! Creature — Phyrexian Beast, 2/3
//!
//! When this creature enters, create a 1/1 red Phyrexian Goblin creature token.
//! Whenever another creature or artifact you control is put into a graveyard from the battlefield,
//! put an oil counter on this creature.
//! Remove three oil counters from this creature: Exile the top card of your library. You may play
//! that card this turn.
// End of the generated card header.
// Phase draft 0a9aaebe29c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Charforger
static PHYREXIAN_GOBLIN: CardDef = Token::PhyrexianGoblinToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    ])),
);

pub static CARD: CardDef = Printed::Charforger
    .abilities(&[
        when_enters(&create_tokens(you(), &PHYREXIAN_GOBLIN, 1)),
        Ability::triggered(&TRIGGER_1).effect(&add_counters(this(), CounterKind::Oil, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Oil, 3)])).effect(
            &sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOBLIN]);
