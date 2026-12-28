// Generated from the card store by `just card header`: notes go below the end marker.
//! Beorn's Hospitality {1}{G}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you
//! control.
//! {5}{G}{G}: This enchantment becomes a Bear creature in addition to its other types and gains
//! "This creature's power and toughness are each equal to the number of lands you control." (This
//! effect doesn't end.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BeornsHospitality
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{5}{G}{G}"))).effect(&modify(
            this(),
            &[
                Modification::AddSubtype(Subtype::Bear),
                Modification::AddTypes(Types::CREATURE),
                Modification::grant(0),
            ],
            Duration::Indefinite,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        // A creature that grants itself this ability has no characteristic-defining ability
        // ([CR 604.3a]): "it is not an ability that an object grants to itself". So it sets
        // the values in layer 7b, not 7a.
        //
        // [CR 604.3a]: https://yawgatog.com/resources/magic-rules/#R6043a
        modifications: &[Modification::SetBasePt(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
