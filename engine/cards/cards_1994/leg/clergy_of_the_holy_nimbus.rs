// Generated from the card store by `just card header`: notes go below the end marker.
//! Clergy of the Holy Nimbus {W}
//! Creature — Human Cleric, 1/1
//!
//! If this creature would be destroyed, regenerate it.
//! {1}: This creature can't be regenerated this turn. Only your opponents may activate this
//! ability.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClergyOfTheHolyNimbus
    .abilities(&[
        Ability::replacing(&Replacement::regenerates_if_destroyed()),
        Ability::activated(Cost::mana(mana("{1}")))
            .effect(&Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::Regenerate(this()),
                    when: When::Never,
                },
                duration: Duration::EndOfTurn,
            })
            .opponents_only(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Clergy of the Holy Nimbus regenerates from Doom Blade")
            .interaction(&[Card::DoomBlade])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::DoomBlade])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::ClergyOfTheHolyNimbus])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::DoomBlade),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::DoomBlade),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::ClergyOfTheHolyNimbus,
                    count: 1,
                }),
            ]),
        Scenario::new("Wrath of God stops Clergy of the Holy Nimbus from regenerating")
            .interaction(&[Card::WrathOfGod])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .hand(P0, &[Card::WrathOfGod])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::ClergyOfTheHolyNimbus])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::WrathOfGod),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::WrathOfGod),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::ClergyOfTheHolyNimbus),
                    count: 1,
                }),
            ]),
    ];
}
