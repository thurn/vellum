// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverquill Command {2}{W}{B}
//! Sorcery
//!
//! Choose two —
//! • Target creature gets +3/+3 and gains flying until end of turn.
//! • Return target creature card with mana value 2 or less from your graveyard to the battlefield.
//! • Target player draws a card and loses 1 life.
//! • Target opponent sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverquillCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(3, 3),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &return_to_battlefield(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        mana_value_at_most(2),
                    ]),
                )],
            ),
            Mode::new(
                &sequence(&[draw(target_player(), 1), lose_life(target_player(), 1)]),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &sacrifice_chosen(target_player(), creature(), 1),
                &[TargetSpec::opponent()],
            ),
        ],
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
