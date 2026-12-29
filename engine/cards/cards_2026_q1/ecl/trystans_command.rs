// Generated from the card store by `just card header`: notes go below the end marker.
//! Trystan's Command {4}{B}{G}
//! Kindred Sorcery — Elf
//!
//! Choose two —
//! • Create a token that's a copy of target Elf you control.
//! • Return one or two target permanent cards from your graveyard to your hand.
//! • Destroy target creature or enchantment.
//! • Creatures target player controls get +3/+3 until end of turn. Untap them.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrystansCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &create_copy(you(), target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .range(1, 2)],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )],
            ),
            Mode::new(
                &sequence(&[
                    modify(
                        permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                        &[Modification::ModifyPt(3, 3)],
                        Duration::EndOfTurn,
                    ),
                    Effect::Untap(permanents_controlled_by(
                        &target_player(),
                        Filter::Types(Types::CREATURE),
                    )),
                ]),
                &[TargetSpec::player()],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
