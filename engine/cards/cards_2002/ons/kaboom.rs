// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaboom! {4}{R}
//! Sorcery
//!
//! Choose any number of target players or planeswalkers. For each of them, reveal cards from the
//! top of your library until you reveal a nonland card, Kaboom! deals damage equal to that card's
//! mana value to that player or planeswalker, then you put the revealed cards on the bottom of your
//! library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The nonland card among those revealed, on the bottom of the library by the time of the damage.
const NONLAND: Objects = matching(&Objects::Those, nonland());

pub static CARD: CardDef = Printed::Kaboom
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&for_each_target(
            0,
            &sequence(&[
                reveal_until(you(), nonland()),
                put_into_library(those(), LibraryPosition::BottomAnyOrder),
                Effect::DealDamage {
                    to: Recipients::target(vellum_card::SpecIx::new(0)),
                    amount: Amount::ManaValue(NONLAND),
                },
            ]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Kaboom deals each player the mana value of the next nonland card")
                .interaction(&[Card::LlanowarElves])
                .hand(P0, &[Card::Kaboom])
                .battlefield(P0, &[Card::Mountain; 5])
                .library(
                    P0,
                    &[Card::GrizzlyBears, Card::Mountain, Card::LlanowarElves],
                )
                .actions(&[
                    ME.casts(Card::Kaboom),
                    ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                    // Picked in turn order, the order the oracles take them in.
                    ME.targets_player(ME),
                    Resolve,
                    // The second player's reveal turned up a land too, so their order is asked.
                    ME.chooses(DecisionKind::ChooseObject, Card::Mountain),
                    ME.life(18),
                    THEM.life(19),
                ]),
        ];
}
