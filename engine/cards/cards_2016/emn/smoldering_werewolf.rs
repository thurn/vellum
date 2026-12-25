// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoldering Werewolf {2}{R}{R}
//! Creature — Werewolf Horror, 3/2
//!
//! When this creature enters, it deals 1 damage to each of up to two target creatures.
//! {4}{R}{R}: Transform this creature.
//!
//! Erupting Dreadwolf
//! Creature — Eldrazi Werewolf, 6/4
//!
//! Whenever this creature attacks, it deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 3a8ca7c6fffc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SmolderingWerewolf,
    PrintedShape::SmolderingWerewolf,
    &[
        Printed::SmolderingWerewolf
            .abilities(&[
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::up_to(
                        2,
                        TargetKind::Permanent,
                        Filter::Types(Types::CREATURE),
                    ))
                    .effect(&Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(1),
                    }),
                Ability::activated(Cost::mana(mana("{4}{R}{R}"))).effect(&transform(this())),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
        Printed::EruptingDreadwolf
            .abilities(&[Ability::triggered(&Trigger::ATTACKS)
                .target(&TargetSpec::any_target())
                .effect(&deal_damage_to_any_target(2))])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
    ],
);
