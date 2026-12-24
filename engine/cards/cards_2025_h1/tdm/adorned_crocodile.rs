// Generated from the card store by `just card header`: notes go below the end marker.
//! Adorned Crocodile {4}{B}
//! Creature — Crocodile, 5/3
//!
//! When this creature dies, create a 2/2 black Zombie Druid creature token.
//! Renew — {B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Adorned Crocodile
static ZOMBIE_DRUID: CardDef = Token::ZombieDruidToken.card();

pub static CARD: CardDef = Printed::AdornedCrocodile
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ZOMBIE_DRUID, 1)),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Renew")])
    .card()
    .creating(&[&ZOMBIE_DRUID]);
