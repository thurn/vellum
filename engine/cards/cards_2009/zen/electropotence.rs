// Generated from the card store by `just card header`: notes go below the end marker.
//! Electropotence {2}{R}
//! Enchantment
//!
//! Whenever a creature you control enters, you may pay {2}{R}. If you do, that creature deals
//! damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread d71a21bac78b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::Electropotence
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            may_pay(you(), mana("{2}{R}")),
            if_then(
                if_you_do(),
                &damage_from(
                    that_card(),
                    &Recipients::target(SpecIx::new(0)),
                    Amount::Power(that_card()),
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
