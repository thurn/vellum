// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran's Armaments {2}
//! Kindred Artifact — Soldier Equipment
//!
//! Equipped creature has "Whenever this creature attacks or blocks, it gets +1/+1 until end of turn
//! for each attacking creature."
//! Whenever a Soldier creature enters, you may attach this Equipment to it.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKERS: Amount =
    Amount::Count(&permanents(Filter::All(&[creature(), Filter::Attacking])));
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Soldier),
    ])),
);

pub static CARD: CardDef = Printed::VeteransArmaments
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .grants(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&Trigger::BLOCKS) }).effect(&modify(
            this(),
            &[Modification::plus_pt_by(&ATTACKERS, &ATTACKERS)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
