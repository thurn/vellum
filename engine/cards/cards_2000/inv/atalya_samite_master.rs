// Generated from the card store by `just card header`: notes go below the end marker.
//! Atalya, Samite Master {3}{W}{W}
//! Legendary Creature — Human Cleric, 2/3
//!
//! {X}, {T}: Choose one —
//! • Prevent the next X damage that would be dealt to target creature this turn. Spend only white
//! mana on X.
//! • You gain X life. Spend only white mana on X.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtalyaSamiteMaster
    .abilities(&[Ability::activated_modal(
        Cost::of(
            mana("{X}"),
            &[CostPart::TAP, CostPart::SpendOnlyOnX(ManaColor::White)],
        ),
        &Modal::choose_one(&[
            Mode::new(
                &prevent_damage(
                    Recipients::Permanents(target()),
                    Prevention::NextAmount(&Amount::X),
                    None,
                    PreventSide::To,
                    false,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::X,
                },
                &[],
            ),
        ]),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // See CR 602.2b: the mode, then X, then the target. Only the two Plains can pay for X.
        Scenario::new("The mode is chosen, then an X that only white mana pays for")
            .battlefield(
                P0,
                &[
                    Card::AtalyaSamiteMaster,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.activates(Card::AtalyaSamiteMaster, 0),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                Resolve,
                ME.life(22),
                ME.tapped(Card::Island, 0),
            ]),
    ];
}
