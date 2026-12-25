// Generated from the card store by `just card header`: notes go below the end marker.
//! Vesuvan Drifter {2}{U}
//! Creature — Shapeshifter, 2/4
//!
//! Flying
//! You may look at the top card of your library any time.
//! At the beginning of each combat, you may reveal the top card of your library. If you reveal a
//! creature card this way, this creature becomes a copy of that card until end of turn, except it
//! has flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VesuvanDrifter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&may(
            you(),
            &sequence(&[
                reveal(top_of_library(&Players::You, 1)),
                if_then(
                    Condition::Is(those(), creature()),
                    &Effect::BecomeCopy {
                        objects: this(),
                        of: those(),
                        except: Some(ExceptIx::new(0)),
                        duration: Duration::EndOfTurn,
                    },
                ),
            ]),
        )),
    ])
    .excepts(&[CopyException(&[CopyChange::AddKeywords(Keywords::FLYING)])])
    .card();
