// Generated from the card store by `just card header`: notes go below the end marker.
//! Horn of Plenty {6}
//! Artifact
//!
//! Whenever a player casts a spell, they may pay {1}. If the player does, they draw a card at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornOfPlenty
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any)).effect(&sequence(&[
            may_pay(that_player(), mana("{1}")),
            if_then(Condition::Did, &delay_for_player(1, Players::ThatPlayer)),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&draw(Players::ThatPlayer, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HORN: &str = Card::HornOfPlenty;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the player who pays draws at the next end step")
                .battlefield(P0, &[HORN, Card::Island, Card::Island, Card::Island])
                .hand(P0, &[Prop::Vanilla])
                .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
                .actions(&[
                    ME.casts(Prop::Vanilla),
                    Resolve,
                    ME.yes(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Hand, Card::Forest, 1),
                ]),
        ];
}
