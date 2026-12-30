// Generated from the card store by `just card header`: notes go below the end marker.
//! Osgir, the Reconstructor {2}{R}{W}
//! Legendary Creature — Giant Artificer, 4/4
//!
//! Vigilance
//! {1}, Sacrifice an artifact: Target creature you control gets +2/+0 until end of turn.
//! {X}, {T}, Exile an artifact card with mana value X from your graveyard: Create two tokens that
//! are copies of the exiled card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OsgirTheReconstructor
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{X}"),
            &[
                CostPart::TAP,
                CostPart::exile(
                    1,
                    Zone::Graveyard,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_is_x()]),
                ),
            ],
        ))
        .x_from_cost()
        .as_a_sorcery()
        .effect(&create_copies_arriving(
            you(),
            Objects::Paid(CostAction::Exile),
            Amount::Fixed(2),
            None,
            &Arrival::NONE,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
