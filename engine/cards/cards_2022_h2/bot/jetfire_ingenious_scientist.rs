// Generated from the card store by `just card header`: notes go below the end marker.
//! Jetfire, Ingenious Scientist {4}{U}
//! Legendary Artifact Creature — Robot, 3/4
//!
//! More Than Meets the Eye {3}{U} (You may cast this card converted for {3}{U}.)
//! Flying
//! Remove one or more +1/+1 counters from among artifacts you control: Target player adds that much
//! {C}. This mana can't be spent to cast nonartifact spells. Convert Jetfire.
//!
//! Jetfire, Air Guardian
//! Legendary Artifact — Vehicle, 3/4
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Flying
//! {U}{U}{U}: Convert Jetfire, then adapt 3. (If it has no +1/+1 counters on it, put three +1/+1
//! counters on it.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

/// "Convert Jetfire."
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));
const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{3}{U}"))];

/// "This mana can't be spent to cast nonartifact spells."
static NOT_FOR_NONARTIFACT_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::JetfireIngeniousScientist,
    PrintedShape::JetfireIngeniousScientist,
    &[
        Printed::JetfireIngeniousScientist
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::activated(Cost::of_parts(&[
                CostPart::remove_counters_among_x(
                    CounterKind::PlusOne,
                    Filter::Types(Types::ARTIFACT),
                ),
            ]))
            .x_not_zero()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                add_restricted_mana_of_kind(
                    target_player(),
                    ManaColor::Colorless,
                    Amount::Paid(PaidAmount::CountersPaid),
                    &NOT_FOR_NONARTIFACT_SPELLS,
                ),
                CONVERT,
            ]))]),
        Printed::JetfireAirGuardian
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::living_metal(),
                Ability::activated(Cost::mana(mana("{U}{U}{U}")))
                    .effect(&sequence(&[CONVERT, Effect::Adapt(3)])),
            ])
            .wordings(&[Wording::of(1).joined(&[Join::Then])]),
    ],
);
