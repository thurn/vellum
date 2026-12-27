// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedron-Field Purists {2}{W}
//! Creature — Human Cleric, 0/3
//!
//! Level up {2}{W} ({2}{W}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-4
//! 1/4
//! If a source would deal damage to you or a creature you control, prevent 1 of that damage.
//! LEVEL 5+
//! 2/5
//! If a source would deal damage to you or a creature you control, prevent 2 of that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_YOU_OR_YOURS: DamageMatch = DamageMatch {
    to: Some(Recipients::Both(
        Players::You,
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
    )),
    ..DamageMatch::ANY
};
const LEVEL: Amount = Amount::Counters(Objects::This, CounterKind::Level);
pub static CARD: CardDef = Printed::HedronFieldPurists
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{2}{W}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 4>(&[Modification::SetBasePt(
            &Amount::Fixed(1),
            &Amount::Fixed(4),
        )])),
        Ability::replacing(&Replacement::prevents_some_damage(&TO_YOU_OR_YOURS, 1)).only_if(
            &Condition::All(&[
                Condition::Compare(LEVEL, Comparison::AtLeast, Amount::Fixed(1)),
                Condition::Compare(LEVEL, Comparison::AtMost, Amount::Fixed(4)),
            ]),
        ),
        Ability::static_ability(&LayerSpec::leveled_from::<5>(&[Modification::SetBasePt(
            &Amount::Fixed(2),
            &Amount::Fixed(5),
        )])),
        Ability::replacing(&Replacement::prevents_some_damage(&TO_YOU_OR_YOURS, 2)).only_if(
            &Condition::Compare(LEVEL, Comparison::AtLeast, Amount::Fixed(5)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
