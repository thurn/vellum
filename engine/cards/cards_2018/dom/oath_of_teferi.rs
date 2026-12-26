// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Teferi {3}{W}{U}
//! Legendary Enchantment
//!
//! When Oath of Teferi enters, exile another target permanent you control. Return it to the
//! battlefield under its owner's control at the beginning of the next end step.
//! You may activate the loyalty abilities of planeswalkers you control twice each turn rather than
//! only once.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathOfTeferi
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)).other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    yours(),
                ])),
                rule: PermanentRule::ActivateLoyaltyTwice,
            },
            when: When::AsUsual,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
