// Generated from the card store by `just card header`: notes go below the end marker.
//! Invocation of Saint Traft {1}{W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature attacks, create a 4/4 white Angel creature token
//! with flying that's tapped and attacking. Exile that token at end of combat."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Invocation of Saint Traft
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::InvocationOfSaintTraft
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        // The delayed ability the granted ability creates (ability 2).
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&exile(Objects::Carried)),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        create_attacking_tokens(you(), &ANGEL, 1, each_opponent()),
        delay_with(2, those()),
    ]))])
    .card()
    .creating(&[&ANGEL]);
