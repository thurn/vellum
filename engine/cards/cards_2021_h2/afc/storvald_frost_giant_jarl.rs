// Generated from the card store by `just card header`: notes go below the end marker.
//! Storvald, Frost Giant Jarl {4}{G}{W}{U}
//! Legendary Creature — Giant, 7/7
//!
//! Ward {3}
//! Other creatures you control have ward {3}.
//! Whenever Storvald enters or attacks, choose one or both —
//! • Target creature has base power and toughness 7/7 until end of turn.
//! • Target creature has base power and toughness 1/1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE_OR_BOTH: Modal = Modal::choose(
    ModeCount::range(1, 2),
    &[
        Mode::new(
            &modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(7),
                    &Amount::Fixed(7),
                )],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(1),
                    &Amount::Fixed(1),
                )],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ],
);

pub static CARD: CardDef = Printed::StorvaldFrostGiantJarl
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::ENTERS).choosing(&ONE_OR_BOTH),
        Ability::triggered(&Trigger::ATTACKS)
            .choosing(&ONE_OR_BOTH)
            .in_paragraph_before(),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{3}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
