// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Rebirth {4}{R}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand. If you return a nonland card to your hand
//! this way, Vengeful Rebirth deals damage equal to that card's mana value to any target.
//! Exile Vengeful Rebirth.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::VengefulRebirth
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(Filter::Whose(&Players::You)),
            TargetSpec::any_target(),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Is(those(), nonland()),
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(1)),
                    amount: Amount::ManaValue(those()),
                },
            ),
            exile(this()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REBIRTH: &str = Card::VengefulRebirth;
    const LANDS: [&str; 6] = [
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Forest,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The card in the graveyard becomes illegal, so no damage is dealt")
            .battlefield(P0, &LANDS)
            .hand(P0, &[REBIRTH])
            .graveyard(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[Card::Swamp])
            .hand(P1, &[Card::Cremate])
            .interaction(&[Card::Cremate])
            .actions(&[
                ME.casts(REBIRTH),
                ME.targets_player(THEM),
                THEM.casts(Card::Cremate),
                Resolve,
                THEM.life(20),
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
                ME.has(Zone::Exile, REBIRTH, 1),
            ]),
        Scenario::new("The card still returns when only the damage target is illegal")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[REBIRTH])
            .graveyard(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(REBIRTH),
                ME.targets(Prop::Vanilla),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Hand, Prop::GreenCreature, 1),
                ME.has(Zone::Exile, REBIRTH, 1),
            ]),
    ];
}
