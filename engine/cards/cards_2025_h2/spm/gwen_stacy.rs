// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwen Stacy {1}{R}
//! Legendary Creature — Human Performer Hero, 2/1
//!
//! When Gwen Stacy enters, exile the top card of your library. You may play that card for as long
//! as you control this creature.
//! {2}{U}{R}{W}: Transform Gwen Stacy. Activate only as a sorcery.
//!
//! Ghost-Spider {2}{U}{R}{W}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! Flying, vigilance, haste
//! Whenever you play a land from exile or cast a spell from exile, put a +1/+1 counter on
//! Ghost-Spider.
//! Remove two counters from Ghost-Spider: Exile the top card of your library. You may play that
//! card this turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static REMOVE_TWO: [CostPart; 1] = [CostPart::remove_any_n(2)];

pub static CARD: CardDef = card_with_shape(
    Card::GwenStacy,
    PrintedShape::GwenStacy,
    &[
        Printed::GwenStacy.abilities(&[
            when_enters(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                    CastTerms::PLAIN.played(),
                ),
            ])),
            Ability::activated(Cost::mana(mana("{2}{U}{R}{W}")))
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
        Printed::GhostSpider
            .keywords(
                Keywords::FLYING
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::HASTE),
            )
            .abilities(&[
                Ability::triggered(&Trigger::plays_from(Players::You, ZoneSet::EXILE))
                    .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
                Ability::activated(Cost::of(ManaCost::NONE, &REMOVE_TWO)).effect(&sequence(&[
                    exile(top_of_library(&you(), 1)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfTurn,
                        CastTerms::PLAIN.played().worded_this_turn(),
                    ),
                ])),
            ]),
    ],
);
