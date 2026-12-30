// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcee, Sharpshooter {1}{R}{W}
//! Legendary Artifact Creature — Robot, 2/2
//!
//! More Than Meets the Eye {R}{W} (You may cast this card converted for {R}{W}.)
//! First strike
//! {1}, Remove one or more +1/+1 counters from Arcee: It deals that much damage to target creature.
//! Convert Arcee.
//!
//! Arcee, Acrobatic Coupe
//! Legendary Artifact — Vehicle, 2/2
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Whenever you cast a spell that targets one or more creatures or Vehicles you control, put that
//! many +1/+1 counters on Arcee. Convert Arcee.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

/// "Convert Arcee."
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));
const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{R}{W}"))];

/// "One or more creatures or Vehicles you control", which the spell targets.
const YOURS: Recipients = Recipients::Permanents(permanents(Filter::All(&[
    Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Vehicle)]),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = card_with_shape(
    Card::ArceeSharpshooter,
    PrintedShape::ArceeSharpshooter,
    &[
        Printed::ArceeSharpshooter
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::FIRST_STRIKE)
            .abilities(&[Ability::activated(Cost::of(
                mana("{1}"),
                &[CostPart::remove_any_number(CounterKind::PlusOne)],
            ))
            .x_not_zero()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Paid(PaidAmount::CountersPaid),
                },
                CONVERT,
            ]))])
            .wordings(&[Wording::of(0).refers(&[(2, Reference::Name)])]),
        Printed::ArceeAcrobaticCoupe
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::living_metal(),
                Ability::triggered(&Trigger::casts(
                    Players::You,
                    Filter::Targets {
                        what: &YOURS,
                        only: false,
                    },
                ))
                .effect(&sequence(&[
                    Effect::AddCounters {
                        objects: this(),
                        kind: CounterKind::PlusOne,
                        count: Amount::Carried,
                    },
                    CONVERT,
                ])),
            ]),
    ],
);
