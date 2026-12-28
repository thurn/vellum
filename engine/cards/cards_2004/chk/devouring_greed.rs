// Generated from the card store by `just card header`: notes go below the end marker.
//! Devouring Greed {2}{B}{B}
//! Sorcery — Arcane
//!
//! As an additional cost to cast this spell, you may sacrifice any number of Spirits.
//! Target player loses 2 life plus 2 life for each Spirit sacrificed this way. You gain that much
//! life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "2 life plus 2 life for each Spirit sacrificed this way".
const LIFE: Amount = Amount::Plus(
    2,
    &Amount::Times(2, &Amount::Count(&Objects::Paid(CostAction::Sacrifice))),
);

pub static CARD: CardDef = Printed::DevouringGreed
    .additional_cost(&[CostPart::sacrifice_any_number(Filter::Subtype(
        Subtype::Spirit,
    ))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::LoseLife {
                player: target_player(),
                amount: LIFE,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GREED: &str = Card::DevouringGreed;
    const SPIRIT: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("two sacrificed Spirits make Devouring Greed drain 6 life")
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        SPIRIT,
                        SPIRIT,
                        SPIRIT,
                    ],
                )
                .hand(P0, &[GREED])
                .actions(&[
                    ME.casts(GREED),
                    ME.targets_player(THEM),
                    ME.picks_up_to(SPIRIT),
                    ME.picks_up_to(SPIRIT),
                    ME.done_picking(),
                    ME.controls(SPIRIT, 1),
                    Resolve,
                    THEM.life(14),
                    ME.life(26),
                ]),
        ];
}
