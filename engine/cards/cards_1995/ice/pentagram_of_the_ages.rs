// Generated from the card store by `just card header`: notes go below the end marker.
//! Pentagram of the Ages {4}
//! Artifact
//!
//! {4}, {T}: The next time a source of your choice would deal damage to you this turn, prevent that
//! damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PentagramOfTheAges
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::NextTime,
            Some(&Filter::Any),
            PreventSide::To,
            false,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARTIFACT: &str = Card::PentagramOfTheAges;
    const GIANT: &str = Card::HillGiant;
    const BOLT: &str = Card::LightningBolt;
    const LAND: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Pentagram of the Ages chooses an attacker while a spell waits")
                .interaction(&[GIANT, BOLT])
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[ARTIFACT, LAND, LAND, LAND, LAND])
                .battlefield(P1, &[GIANT, Card::Mountain])
                .hand(P1, &[BOLT])
                .actions(&[
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    ME.passes(),
                    THEM.attacks_with(GIANT),
                    THEM.casts(BOLT),
                    THEM.targets_player(ME),
                    ME.activates(ARTIFACT, 0),
                    Resolve,
                    ME.picks(GIANT),
                    Resolve,
                    ME.life(17),
                    advance_to(2, TurnStep::EndOfCombat),
                    ME.life(17),
                ]),
        ];
}
