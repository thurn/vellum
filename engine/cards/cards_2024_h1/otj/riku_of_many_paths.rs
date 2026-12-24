// Generated from the card store by `just card header`: notes go below the end marker.
//! Riku of Many Paths {G}{U}{R}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Whenever you cast a modal spell, choose up to X, where X is the number of times you chose a mode
//! for that spell —
//! • Exile the top card of your library. Until the end of your next turn, you may play it.
//! • Put a +1/+1 counter on Riku. It gains trample until end of turn.
//! • Create a 1/1 blue Bird creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

static PATHS: Modal = Modal::choose(
    ModeCount::up_to(&Amount::ModesChosen, 3),
    &[
        Mode::new(
            &sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]),
            &[],
        ),
        Mode::new(
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ]),
            &[],
        ),
        Mode::new(&create_tokens(you(), &BIRD, 1), &[]),
    ],
);

pub static CARD: CardDef = Printed::RikuOfManyPaths
    .abilities(&[Ability::triggered(&Trigger::casts(you(), Filter::Modal)).choosing(&PATHS)])
    .card()
    .creating(&[&BIRD]);
