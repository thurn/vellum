// Generated from the card store by `just card header`: notes go below the end marker.
//! Nurturing Presence {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever a creature you control enters, this creature gets +1/+1 until
//! end of turn."
//! When this Aura enters, create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (unread 6c1b00eb284d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nurturing Presence
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NurturingPresence
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        when_enters(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .grants(&[Ability::triggered(&TRIGGER_1).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card()
    .creating(&[&SPIRIT]);
