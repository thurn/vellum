// Generated from the card store by `just card header`: notes go below the end marker.
//! Breeches, Eager Pillager {2}{R}
//! Legendary Creature — Goblin Pirate, 3/3
//!
//! First strike
//! Whenever a Pirate you control attacks, choose one that hasn't been chosen this turn —
//! • Create a Treasure token.
//! • Target creature can't block this turn.
//! • Exile the top card of your library. You may play it this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static PIRATE_ATTACKS: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Pirate),
        Filter::Whose(&Players::You),
    ])),
);

static UNCHOSEN: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN_THIS_TURN,
    &[
        Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ]),
            &[],
        ),
    ],
);

pub static CARD: CardDef = Printed::BreechesEagerPillager
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&PIRATE_ATTACKS).choosing(&UNCHOSEN)])
    .card()
    .creating(&[&TREASURE]);
