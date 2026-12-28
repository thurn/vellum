// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Reaper, Lethal Legionnaire {3}{B}
//! Legendary Creature — Human Villain, 3/4
//!
//! Whenever Grim Reaper attacks, you may pay {3}{B}. When you do, return target creature card from
//! your graveyard to the battlefield tapped and attacking with a finality counter on it. (If a
//! creature with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

const RETURN: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: true,
    linked: false,
    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::GrimReaperLethalLegionnaire
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{3}{B}")),
            reflexive(if_you_do(), 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ])))
            .effect(&put_onto_battlefield(&RETURN)),
    ])
    .card();
