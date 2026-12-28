// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline of Lightning {2}{R}{R}
//! Enchantment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! Whenever you cast a spell, you may pay {1}. If you do, this enchantment deals 1 damage to target
//! player or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEGIN_ON_BATTLEFIELD: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::LeylineOfLightning
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(if_you_do(), &deal_damage_to_any_target(1)),
            ])),
    ])
    .card();
