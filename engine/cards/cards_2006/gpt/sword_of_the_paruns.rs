// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of the Paruns {4}
//! Artifact — Equipment
//!
//! As long as equipped creature is tapped, tapped creatures you control get +2/+0.
//! As long as equipped creature is untapped, untapped creatures you control get +0/+2.
//! {3}: You may tap or untap equipped creature.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwordOfTheParuns
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Tapped,
            ])),
            condition: Some(Condition::Is(Objects::AttachedTo, Filter::Tapped)),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Tapped),
            ])),
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Not(&Filter::Tapped),
            )),
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        // Nothing equipped is nothing to tap or untap, so there is nothing to ask.
        Ability::activated(Cost::mana(mana("{3}"))).effect(&Effect::If {
            condition: Condition::Is(Objects::AttachedTo, Filter::Types(Types::CREATURE)),
            then: &may(
                you(),
                &if_else(
                    Condition::Is(Objects::AttachedTo, Filter::Tapped),
                    &Effect::Untap(Objects::AttachedTo),
                    &Effect::Tap(Objects::AttachedTo),
                ),
            ),
            otherwise: None,
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWORD: &str = Card::SwordOfTheParuns;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sword of the Paruns asks nothing with nothing equipped")
                .battlefield(P0, &[SWORD, Card::Plains, Card::Plains, Card::Plains])
                .actions(&[ME.activates(SWORD, 2), Resolve, ME.life(20)]),
        ];
}
