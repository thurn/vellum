// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainweb Aracnir {G}
//! Creature — Spider, 1/2
//!
//! Reach
//! When this creature enters, it deals damage equal to its power to target creature with flying an
//! opponent controls.
//! Escape—{3}{G}{G}, Exile four other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with three +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 9e7a4640b1cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainwebAracnir
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{3}{G}{G}"),
        parts: &[CostPart::exile_other(4, Zone::Graveyard, Filter::Any)],
    }])
    .card();
