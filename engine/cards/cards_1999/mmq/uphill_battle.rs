// Generated from the card store by `just card header`: notes go below the end marker.
//! Uphill Battle {2}{R}
//! Enchantment
//!
//! Creatures played by your opponents enter tapped.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UphillBattle
    .abilities(&[Ability::replacing(&Replacement::enter_tapped_if_played(
        &Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BATTLE: &str = Card::UphillBattle;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature that an opponent casts enters tapped")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[BATTLE])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.casts(Prop::Vanilla),
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("a land creature that an opponent plays enters tapped")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[BATTLE])
            .hand(P1, &[Card::DryadArbor])
            .actions(&[
                THEM.plays(Card::DryadArbor),
                THEM.tapped(Card::DryadArbor, 1),
            ]),
        Scenario::new("a creature that you cast enters untapped")
            .battlefield(P0, &[BATTLE, Card::Island, Card::Island])
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.tapped(Prop::Vanilla, 0),
            ]),
        Scenario::new("an opponent's creature tokens enter untapped")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[BATTLE])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .hand(P1, &[Card::RaiseTheAlarm])
            .interaction(&[Card::RaiseTheAlarm, "Soldier Token"])
            .actions(&[
                THEM.casts(Card::RaiseTheAlarm),
                Resolve,
                THEM.tapped("Soldier Token", 0),
            ]),
        Scenario::new("a creature countered and put onto the battlefield was not played")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    BATTLE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[Card::Desertion])
            .hand(P1, &[Prop::Vanilla])
            .interaction(&[Card::Desertion])
            .actions(&[
                THEM.casts(Prop::Vanilla),
                ME.casts(Card::Desertion),
                ME.controls(Prop::Vanilla, 1),
                ME.tapped(Prop::Vanilla, 0),
            ]),
    ];
}
