// Generated from the card store by `just card header`: notes go below the end marker.
//! There and Back Again {3}{R}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Up to one target creature can't block for as long as you control this Saga. The Ring tempts
//! you.
//! II — Search your library for a Mountain card, put it onto the battlefield, then shuffle.
//! III — Create Smaug, a legendary 6/6 red Dragon creature token with flying, haste, and "When
//! Smaug dies, create fourteen Treasure tokens."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static SMAUG: CardDef = Token::Smaug
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &TREASURE, 14))])
    .card()
    .creating(&[&TREASURE]);

pub static CARD: CardDef = Printed::ThereAndBackAgain
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
                ring_tempts(you()),
            ])),
        Ability::chapter(2).effect(&search(
            you(),
            Filter::Subtype(Subtype::Mountain),
            Found::OntoBattlefield,
        )),
        Ability::chapter(3).effect(&create_tokens(you(), &SMAUG, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[
        &SMAUG,
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
