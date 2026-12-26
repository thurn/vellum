// Generated from the card store by `just card header`: notes go below the end marker.
//! Unlucky Witness {R}
//! Creature — Human Citizen, 1/1
//!
//! When this creature dies, exile the top two cards of your library. Until your next end step, you
//! may play one of those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnluckyWitness
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        exile(top_of_library(&you(), 2)),
        permit_cast(
            you(),
            those(),
            Duration::UntilYourNextEndStep,
            CastTerms::PLAIN.played().once(),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WITNESS: &str = Card::UnluckyWitness;
    const BOLT: &str = Card::LightningBolt;

    const fn can_cast_bolt(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Exile,
            card: BOLT,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("playing the exiled land uses up the permission for the other card")
                .interaction(&[BOLT, Card::Shock])
                .hand(P0, &[Card::Shock, Card::Shock])
                .battlefield(P0, &[WITNESS, Card::Mountain, Card::Mountain])
                .library(P0, &[Card::Forest, BOLT])
                .actions(&[
                    ME.casts(Card::Shock),
                    ME.targets(WITNESS),
                    Resolve,
                    Resolve,
                    can_cast_bolt(true),
                    ME.plays(Card::Forest),
                    ME.controls(Card::Forest, 1),
                    can_cast_bolt(false),
                ]),
        ];
}
