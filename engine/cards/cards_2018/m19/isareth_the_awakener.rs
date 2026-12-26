// Generated from the card store by `just card header`: notes go below the end marker.
//! Isareth the Awakener {1}{B}{B}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Deathtouch
//! Whenever Isareth attacks, you may pay {X}. When you do, return target creature card with mana
//! value X from your graveyard to the battlefield with a corpse counter on it. If that creature
//! would leave the battlefield, exile it instead of putting it anywhere else.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature card with mana value X from your graveyard", where X is what was paid: the
/// reflexive ability carries it.
const PAID_FOR: Filter = Filter::All(&[
    creature(),
    Filter::Whose(&Players::You),
    Filter::stat(
        Stat::ManaValue,
        Comparison::Equal,
        StatValue::Amount(&Amount::Carried),
    ),
]);

const RETURN: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::Corpse, Amount::Fixed(1))],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::IsarethTheAwakener
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{X}")),
            reflexive_carrying(if_you_do(), 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(PAID_FOR))
            .effect(&sequence(&[
                put_onto_battlefield(&RETURN),
                exile_instead_if_it_leaves(those()),
            ])),
    ])
    .card();
