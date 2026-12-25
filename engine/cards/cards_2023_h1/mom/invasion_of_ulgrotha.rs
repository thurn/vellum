// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Ulgrotha {4}{B}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, it deals 3 damage to any other target and you gain 3 life.
//!
//! Grandmother Ravi Sengir
//! Legendary Creature — Human Wizard, 3/3
//!
//! Flying
//! Whenever a creature an opponent controls dies, put a +1/+1 counter on Grandmother Ravi Sengir
//! and you gain 1 life.
// End of the generated card header.
// Provisional (unread 5c78a91ede0e, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfUlgrotha,
    PrintedShape::InvasionOfUlgrotha,
    &[
        Printed::InvasionOfUlgrotha
            .abilities(&[
                Ability::siege(),
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::any_target().other())
                    .effect(&sequence(&[
                        deal_damage_to_any_target(3),
                        gain_life(you(), 3),
                    ])),
            ])
            .wordings(&[Wording::of(1).joined(&[Join::And])]),
        Printed::GrandmotherRaviSengir
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                gain_life(you(), 1),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::And])]),
    ],
);
