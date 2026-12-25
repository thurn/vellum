// Generated from the card store by `just card header`: notes go below the end marker.
//! No Witnesses {2}{W}{W}
//! Sorcery
//!
//! Each player who controls the most creatures investigates. Then destroy all creatures. (To
//! investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

/// The creatures that "you" control, read for each player in turn by [`Amount::Most`].
const YOUR_CREATURES: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::You,
    filter: creature(),
});
const THEIR_CREATURES: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::ThatPlayer,
    filter: creature(),
});
const CONTROLS_THE_MOST_CREATURES: Condition = Condition::Compare(
    THEIR_CREATURES,
    Comparison::AtLeast,
    Amount::Most(Players::EachPlayer, &YOUR_CREATURES),
);

static THAT_PLAYER_INVESTIGATES: KeywordEffect = KeywordEffect::Investigate {
    player: Players::ThatPlayer,
    count: 1,
    token: &CLUE,
};

pub static CARD: CardDef = Printed::NoWitnesses
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &if_then(
                CONTROLS_THE_MOST_CREATURES,
                &Effect::Keyword(&THAT_PLAYER_INVESTIGATES),
            ),
        ),
        destroy(permanents(creature())),
    ]))])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLAINS: &[&str] = &[Card::Plains, Card::Plains, Card::Plains, Card::Plains];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("No Witnesses: only the player with the most creatures investigates")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::NoWitnesses])
            .actions(&[
                ME.casts(Card::NoWitnesses),
                Resolve,
                ME.controls("Clue Token", 1),
                THEM.controls("Clue Token", 0),
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("No Witnesses: players tied for the most creatures each investigate")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::NoWitnesses])
            .actions(&[
                ME.casts(Card::NoWitnesses),
                Resolve,
                ME.controls("Clue Token", 1),
                THEM.controls("Clue Token", 1),
            ]),
        Scenario::new("No Witnesses: with no creatures, each player investigates")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, PLAINS)
            .hand(P0, &[Card::NoWitnesses])
            .actions(&[
                ME.casts(Card::NoWitnesses),
                Resolve,
                ME.controls("Clue Token", 1),
                THEM.controls("Clue Token", 1),
            ]),
    ];
}
