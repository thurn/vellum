// Generated from the card store by `just card header`: notes go below the end marker.
//! Blaster, Combat DJ {3}{R}{G}
//! Legendary Artifact Creature — Robot, 3/3
//!
//! More Than Meets the Eye {1}{R}{G} (You may cast this card converted for {1}{R}{G}.)
//! Other nontoken artifact creatures and Vehicles you control have modular 1. (They enter with an
//! additional +1/+1 counter on them. When they die, you may put their +1/+1 counters on target
//! artifact creature.)
//! Whenever you put one or more +1/+1 counters on Blaster, convert it.
//!
//! Blaster, Morale Booster
//! Legendary Artifact
//!
//! Modular 3
//! {X}, {T}: Move X +1/+1 counters from Blaster onto another target artifact. That artifact gains
//! haste until end of turn. If Blaster has no +1/+1 counters on it, convert it. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{KeywordEffect, Subject};

/// "Convert it."
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));
const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{1}{R}{G}"))];

/// "Move X +1/+1 counters from Blaster onto another target artifact."
static MOVE: KeywordEffect = KeywordEffect::MoveCounters {
    from: this(),
    to: target(),
    kind: CounterKind::PlusOne,
    count: Amount::X,
};

pub static CARD: CardDef = card_with_shape(
    Card::BlasterCombatDj,
    PrintedShape::BlasterCombatDj,
    &[
        Printed::BlasterCombatDj
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::Other(&permanents(Filter::All(&[
                        nontoken(),
                        Filter::AnyOf(&[
                            Filter::All(&[Filter::Types(Types::ARTIFACT), creature()]),
                            Filter::Subtype(Subtype::Vehicle),
                        ]),
                        yours(),
                    ]))),
                    condition: None,
                    modifications: &[Modification::grant(0), Modification::grant(1)],
                }),
                Ability::triggered(
                    &const {
                        Trigger::counters_put(Some(CounterKind::PlusOne), Subject::This)
                            .batched()
                            .whose(Players::You)
                    },
                )
                .effect(&CONVERT),
            ])
            .grants(&[Ability::modular(1), Ability::modular_dies()])
            .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])]),
        Printed::BlasterMoraleBooster
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::modular(3),
                Ability::modular_dies(),
                Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
                    .as_a_sorcery()
                    .target(
                        &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                            .other(),
                    )
                    .effect(&sequence(&[
                        Effect::Keyword(&MOVE),
                        modify(
                            target(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::EndOfTurn,
                        ),
                        if_then(
                            Condition::Compare(
                                Amount::Counters(this(), CounterKind::PlusOne),
                                Comparison::Equal,
                                Amount::Fixed(0),
                            ),
                            &CONVERT,
                        ),
                    ])),
            ])
            .wordings(&[Wording::of(2).refers(&[(1, Reference::That(ReferenceNoun::Artifact))])]),
    ],
);
