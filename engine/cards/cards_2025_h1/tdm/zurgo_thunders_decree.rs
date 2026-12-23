// Generated from the card store by `just card header`: notes go below the end marker.
//! Zurgo, Thunder's Decree {R}{W}{B}
//! Legendary Creature — Orc Warrior, 2/4
//!
//! Mobilize 2 (Whenever this creature attacks, create two tapped and attacking 1/1 red Warrior
//! creature tokens. Sacrifice them at the beginning of the next end step.)
//! During your end step, Warrior tokens you control have "This token can't be sacrificed."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::ZurgoThundersDecree
    .abilities(&[
        Ability::mobilize(&sequence(&Ability::mobilize_steps(
            Amount::Fixed(2),
            2,
            &WARRIOR,
        ))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Warrior),
                Filter::Token,
                yours(),
            ])),
            condition: Some(during(Some(Players::You), TurnPoint::Step(TurnStep::End))),
            modifications: &[Modification::grant(0)],
        }),
        Ability::mobilize_sacrifice(),
    ])
    .grants(&[Ability::rule_change(&CANT_BE_SACRIFICED)])
    .card()
    .creating(&[&WARRIOR]);
