// Generated from the card store by `just card header`: notes go below the end marker.
//! Flameskull {1}{R}{R}
//! Creature — Skeleton, 3/1
//!
//! Flying
//! This creature can't block.
//! Rejuvenation — When this creature dies, exile it. If you do, exile the top card of your library.
//! Until the end of your next turn, you may play one of those cards. (If you cast Flameskull this
//! way, you can't play the other card, and vice versa.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flameskull
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            if_then(
                if_you_do(),
                &sequence(&[
                    exile(top_of_library(&you(), 1)),
                    permit_cast(
                        you(),
                        Objects::ExiledThisWay,
                        Duration::EndOfYourNextTurn,
                        CastTerms::PLAIN.played().once(),
                    ),
                ]),
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Rejuvenation")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKULL: &str = Card::Flameskull;

    const fn can_cast_skull(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Exile,
            card: SKULL,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("playing the exiled land uses up the permission to cast Flameskull")
                .interaction(&[Card::Shock])
                .hand(P0, &[Card::Shock, Card::Shock])
                .battlefield(
                    P0,
                    &[
                        SKULL,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .library(P0, &[Card::Forest])
                .actions(&[
                    ME.casts(Card::Shock),
                    ME.targets(SKULL),
                    Resolve,
                    Resolve,
                    can_cast_skull(true),
                    ME.plays(Card::Forest),
                    ME.controls(Card::Forest, 1),
                    can_cast_skull(false),
                ]),
        ];
}
