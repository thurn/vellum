// Generated from the card store by `just card header`: notes go below the end marker.
//! Mjölnir, Hammer of Thor {3}{R}
//! Legendary Artifact — Equipment
//!
//! When Mjölnir enters, it deals 4 damage to up to one target creature.
//! Double all damage equipped creature would deal.
//! Equip worthy {1} (A creature is worthy if it's a legendary non-Villain that's red and/or white.)
//! {2}{R}, Discard this card: It deals 2 damage to each creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::MjolnirHammerOfThor
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::AttachedTo),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::Multiply(2),
        }),
        Ability::equip_worthy(mana("{1}")),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(2),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(3).refers(&[(1, Reference::It)]),
    ])
    .card();
