// Generated from the card store by `just card header`: notes go below the end marker.
//! Imposing Grandeur {4}{R}
//! Sorcery
//!
//! Each player may discard their hand and draw cards equal to the greatest mana value of a
//! commander they own on the battlefield or in the command zone.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "The greatest mana value of a commander they own on the battlefield or in the command zone".
/// `Amount::Most` over that one player reads the amount with that player as "you".
const THEIR_COMMANDER_MV: Amount =
    Amount::Greatest(Stat::ManaValue, &COMMANDERS_IN_PLAY_OR_COMMAND_ZONE);

pub static CARD: CardDef = Printed::ImposingGrandeur
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &may(
            that_player(),
            &sequence(&[
                discard_cards(hand_of(&that_player())),
                Effect::Draw {
                    player: that_player(),
                    count: Amount::Most(Players::ThatPlayer, &THEIR_COMMANDER_MV),
                },
            ]),
        ),
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each player draws for their own commander's mana value")
                .format(GameFormat::Commander)
                .command_zone(P0, &[Card::GrizzlyBears])
                .command_zone(P1, &[Card::MyrEnforcer])
                .battlefield(P0, &[Card::Mountain; 5])
                .hand(P0, &[Card::ImposingGrandeur])
                .library(P0, &[Card::Island; 8])
                .library(P1, &[Card::Island; 8])
                .interaction(&[Card::MyrEnforcer])
                .actions(&[
                    ME.casts(Card::ImposingGrandeur),
                    Resolve,
                    ME.answers(DecisionKind::YesNo, Pick::Yes),
                    THEM.answers(DecisionKind::YesNo, Pick::Yes),
                    ME.has_cards(Zone::Hand, 2),
                    THEM.has_cards(Zone::Hand, 7),
                ]),
        ];
}
