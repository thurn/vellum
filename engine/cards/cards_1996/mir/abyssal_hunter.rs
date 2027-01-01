// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Hunter {3}{B}
//! Creature — Human Assassin, 1/1
//!
//! {B}, {T}: Tap target creature. This creature deals damage equal to its power to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalHunter
    .abilities(
        &[Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: this(),
                    to: &Recipients::Permanents(target()),
                    amount: Amount::Power(this()),
                }),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Abyssal Hunter still deals its damage after being returned to hand")
                .interaction(&[Card::Boomerang])
                .battlefield(P0, &[Card::Swamp, Card::AbyssalHunter])
                .battlefield(P1, &[Card::Island, Card::Island, Prop::Flier])
                .hand(P1, &[Card::Boomerang])
                .actions(&[
                    ME.activates(Card::AbyssalHunter, 0),
                    ME.targets(Prop::Flier),
                    THEM.casts(Card::Boomerang),
                    THEM.targets(Card::AbyssalHunter),
                    Resolve,
                    ME.has(Zone::Hand, Card::AbyssalHunter, 1),
                    THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ]),
        ];
}
