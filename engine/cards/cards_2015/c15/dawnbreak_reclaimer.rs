// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnbreak Reclaimer {4}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flying
//! At the beginning of your end step, choose a creature card in an opponent's graveyard, then that
//! player chooses a creature card in your graveyard. You may return those cards to the battlefield
//! under their owners' control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOURS: Objects = cards_in(Zone::Graveyard, &Players::You, creature());
static THEIRS: Objects = cards_in(Zone::Graveyard, &Players::EachOpponent, creature());

/// For the card chosen in an opponent's graveyard: its owner chooses one in yours, and you may
/// return both.
static ANSWER_AND_RETURN: Effect = sequence(&[
    choose(
        Players::OwnerOf(Objects::Each),
        cards_in(Zone::Graveyard, &Players::You, creature()),
        Prompt::new(Purpose::Choose).most(1),
    ),
    may(
        you(),
        &put_onto_battlefield(&onto_battlefield(Objects::And(
            &Objects::Each,
            &Objects::Those,
        ))),
    ),
]);

/// With no creature card in an opponent's graveyard, you still choose an opponent to choose one
/// in yours (the card's ruling of 2015-11-04).
static ANSWER_ALONE: Effect = sequence(&[
    choose_value(you(), ChosenKind::Opponent),
    choose(
        Players::Chosen,
        cards_in(Zone::Graveyard, &Players::You, creature()),
        Prompt::new(Purpose::Choose).most(1),
    ),
    may(you(), &put_onto_battlefield(&onto_battlefield(those()))),
]);

// A sequence of one, so the text renderer reads the choice and its fallback as one passage.
static CHOOSE_AND_RETURN: Effect = sequence(&[if_else(
    exists(&THEIRS),
    &sequence(&[
        choose(you(), THEIRS, Prompt::new(Purpose::Choose).most(1)),
        for_each_object(those(), &ANSWER_AND_RETURN),
    ]),
    &if_then(exists(&YOURS), &ANSWER_ALONE),
)]);

pub static CARD: CardDef = Printed::DawnbreakReclaimer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&CHOOSE_AND_RETURN),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RECLAIMER: &str = Card::DawnbreakReclaimer;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "with no opposing creature card you still choose who picks from your graveyard",
    )
    .seats(3)
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(P0, &[RECLAIMER])
    .graveyard(P0, &[Prop::Vanilla])
    .library(P0, &[Card::Island; 3])
    .library(P1, &[Card::Island; 3])
    .library(P2, &[Card::Island; 3])
    .actions(&[
        advance_to(1, TurnStep::End),
        Resolve,
        ME.chooses_player(Player(P2)),
        ME.yes(),
        ME.controls(Prop::Vanilla, 1),
    ])];
}
