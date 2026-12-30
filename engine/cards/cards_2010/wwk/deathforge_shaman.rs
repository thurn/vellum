// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathforge Shaman {4}{R}
//! Creature — Ogre Shaman, 4/3
//!
//! Multikicker {R} (You may pay an additional {R} any number of times as you cast this spell.)
//! When this creature enters, it deals damage to target player or planeswalker equal to twice the
//! number of times it was kicked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathforgeShaman
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(vellum_card::SpecIx::new(0)),
            amount: Amount::Times(2, &Amount::Paid(PaidAmount::TimesKicked)),
        })])
    .casting(&[CastingOption::Multikicker(mana("{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAMAN: &str = Card::DeathforgeShaman;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The ability uses the creature's last known information (see CR 608.2h).
        // The second Lightning Bolt has the game stop before the ability resolves.
        Scenario::new("Deathforge Shaman killed in response still deals 6 for its three kicks")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain; 8])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P0, &[SHAMAN])
            .hand(P1, &[BOLT; 2])
            .actions(&[
                ME.casts(SHAMAN),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                Resolve,
                ME.targets_player(THEM),
                THEM.casts(BOLT),
                THEM.targets(SHAMAN),
                Resolve,
                ME.has(Zone::Graveyard, SHAMAN, 1),
                stack(1),
                THEM.life(20),
                Resolve,
                THEM.life(14),
            ]),
    ];
}
