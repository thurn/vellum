// Generated from the card store by `just card header`: notes go below the end marker.
//! Innocuous Researcher {3}{G}
//! Creature — Centaur Detective, 3/4
//!
//! Parley — Whenever this creature attacks, each player reveals the top card of their library. For
//! each nonland card revealed this way, you investigate. Then each player draws a card.
//! At the beginning of your end step, you may untap all lands you control. If you do, you can't
//! cast spells until your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate_times};

static INVESTIGATE: KeywordEffect = investigate_times(&NONLAND_REVEALED_COUNT);

static NO_SPELLS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

pub static CARD: CardDef = Printed::InnocuousResearcher
    .abilities(&[
        whenever_attacks(&sequence(&[
            reveal(top_of_library(&Players::EachPlayer, 1)),
            Effect::Keyword(&INVESTIGATE),
            draw(each_player(), 1),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(
                you(),
                &Effect::Untap(permanents_controlled_by(
                    &Players::You,
                    Filter::Types(Types::LAND),
                )),
            ),
            if_then(
                if_you_do(),
                &change_rule(&NO_SPELLS, Duration::UntilYourNextTurn),
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Parley")])
    .card()
    .creating(&[&CLUE]);
