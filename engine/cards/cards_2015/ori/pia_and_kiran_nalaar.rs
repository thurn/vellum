// Generated from the card store by `just card header`: notes go below the end marker.
//! Pia and Kiran Nalaar {2}{R}{R}
//! Legendary Creature — Human Artificer, 2/2
//!
//! When Pia and Kiran Nalaar enters, create two 1/1 colorless Thopter artifact creature tokens with
//! flying.
//! {2}{R}, Sacrifice an artifact: Pia and Kiran Nalaar deals 2 damage to any target.
// End of the generated card header.
// Phase draft ac83b68d7922: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Pia and Kiran Nalaar
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PiaAndKiranNalaar
    .abilities(&[
        when_enters(&create_tokens(you(), &THOPTER, 2)),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2)),
    ])
    .card()
    .creating(&[&THOPTER]);
