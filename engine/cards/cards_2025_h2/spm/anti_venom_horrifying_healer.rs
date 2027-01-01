// Generated from the card store by `just card header`: notes go below the end marker.
//! Anti-Venom, Horrifying Healer {W}{W}{W}{W}{W}
//! Legendary Creature — Symbiote Hero, 5/5
//!
//! When Anti-Venom enters, if he was cast, return target creature card from your graveyard to the
//! battlefield.
//! If damage would be dealt to Anti-Venom, prevent that damage and put that many +1/+1 counters on
//! him.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AntiVenomHorrifyingHealer
    .abilities(&[
        when_enters(&return_to_battlefield(target()))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), yours()]),
            ))
            .only_if(&Condition::WasCast(Objects::This)),
        Ability::replacing(&Replacement::prevents_damage_for_counters(
            CounterKind::PlusOne,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANTI_VENOM: &str = Card::AntiVenomHorrifyingHealer;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Anti-Venom is cast and returns a creature card from the graveyard")
                .hand(P0, &[ANTI_VENOM])
                .battlefield(P0, &[Card::Plains; 5])
                .graveyard(P0, &[BEAR, Prop::Artifact])
                .actions(&[
                    ME.casts(ANTI_VENOM),
                    Resolve,
                    Resolve,
                    ME.controls(BEAR, 1),
                    ME.has(Zone::Graveyard, Prop::Artifact, 1),
                ]),
        ];
}
