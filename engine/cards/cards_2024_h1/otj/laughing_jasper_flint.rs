// Generated from the card store by `just card header`: notes go below the end marker.
//! Laughing Jasper Flint {1}{B}{R}
//! Legendary Creature — Lizard Rogue, 4/3
//!
//! Creatures you control but don't own are Mercenaries in addition to their other types.
//! At the beginning of your upkeep, exile the top X cards of target opponent's library, where X is
//! the number of outlaws you control. Until end of turn, you may cast spells from among those
//! cards, and mana of any type can be spent to cast those spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const OUTLAWS_YOU_CONTROL: Filter = Filter::All(&[Filter::OUTLAW, yours()]);

/// "The top X cards of target opponent's library, where X is the number of outlaws you control."
const TOP_X: Objects = top_of_library_amount(
    &const { target_player() },
    &Amount::Count(&permanents(OUTLAWS_YOU_CONTROL)),
);

pub static CARD: CardDef = Printed::LaughingJasperFlint
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Owned(&Players::You)),
            ])),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Mercenary)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                exile(TOP_X),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.any_mana(),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
