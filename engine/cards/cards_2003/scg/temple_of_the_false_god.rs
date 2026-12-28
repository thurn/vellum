// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple of the False God
//! Land
//!
//! {T}: Add {C}{C}. Activate only if you control five or more lands.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleOfTheFalseGod
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(5),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEMPLE: &str = Card::TempleOfTheFalseGod;
    const ANGEL: &str = Card::SerraAngel;
    const PLAINS: &str = Card::Plains;

    const fn angel_castable(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: ANGEL,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Temple of the False God makes no mana with only four lands")
            .interaction(&[ANGEL])
            .hand(P0, &[ANGEL])
            .battlefield(P0, &[TEMPLE, PLAINS, PLAINS, PLAINS])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                angel_castable(false),
            ]),
        Scenario::new("Temple of the False God makes two mana with five lands")
            .battlefield(P0, &[TEMPLE, PLAINS, PLAINS, PLAINS, PLAINS])
            .actions(&[ME.activates(TEMPLE, 0), ME.mana(ManaColor::Colorless, 2)]),
    ];
}
