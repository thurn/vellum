// Generated from the card store by `just card header`: notes go below the end marker.
//! Pink Horror {3}{U}{R}
//! Creature — Demon Horror, 4/4
//!
//! Coruscating Flames — Whenever you cast an instant or sorcery spell, this creature deals 2 damage
//! to any target.
//! Split — When this creature dies, create two 2/2 blue and red Demon Horror creature tokens named
//! Blue Horror with "Whenever you cast an instant or sorcery spell, this token deals 1 damage to
//! any target."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pink Horror
static BLUE_HORROR: CardDef = Token::BlueHorror
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();

pub static CARD: CardDef = Printed::PinkHorror
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &BLUE_HORROR, 2)),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Coruscating Flames"),
        FlavorWord::new(1, "Split"),
    ])
    .card()
    .creating(&[&BLUE_HORROR]);
