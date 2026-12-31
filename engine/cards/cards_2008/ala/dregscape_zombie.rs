// Generated from the card store by `just card header`: notes go below the end marker.
//! Dregscape Zombie {1}{B}
//! Creature — Zombie, 2/1
//!
//! Unearth {B} ({B}: Return this card from your graveyard to the battlefield. It gains haste. Exile
//! it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a
//! sorcery.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DregscapeZombie
    .abilities(&[Ability::unearth(mana("{B}"), 1), Ability::unearth_exile()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An unearthed Dregscape Zombie that phases out is not exiled")
                .interaction(&[Card::TeferisVeil])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::TeferisVeil, Card::Swamp])
                .graveyard(P0, &[Card::DregscapeZombie])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::activate(P0, Card::DregscapeZombie, 0),
                    Action::choose(P0, DecisionKind::Attacker, Card::DregscapeZombie),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::DregscapeZombie),
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 18,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::DregscapeZombie),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::DregscapeZombie),
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::DregscapeZombie,
                        count: 1,
                    }),
                ]),
        ];
}
