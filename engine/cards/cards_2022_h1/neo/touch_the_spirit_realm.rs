// Generated from the card store by `just card header`: notes go below the end marker.
//! Touch the Spirit Realm {2}{W}
//! Enchantment
//!
//! When this enchantment enters, exile up to one target artifact or creature until this enchantment
//! leaves the battlefield.
//! Channel — {1}{W}, Discard this card: Exile target artifact or creature. Return it to the
//! battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 53ba921e49cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TouchTheSpiritRealm
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::channel(mana("{1}{W}"))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::Name)]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();
