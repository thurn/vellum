// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska the Unseen {3}{B}{G}
//! Legendary Planeswalker — Vraska, loyalty 5
//!
//! +1: Until your next turn, whenever a creature deals combat damage to Vraska, destroy that
//! creature.
//! −3: Destroy target nonland permanent.
//! −7: Create three 1/1 black Assassin creature tokens with "Whenever this token deals combat
//! damage to a player, that player loses the game."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;
// Token printings as made by: Vraska the Unseen
static ASSASSIN: CardDef = Token::AssassinToken
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&lose_game(that_player())),
    ])
    .card();

pub static CARD: CardDef = Printed::VraskaTheUnseen
    .abilities(&[
        Ability::loyalty(1).effect(&grant_trigger(3)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-7)).effect(&create_tokens(you(), &ASSASSIN, 3)),
        Ability::triggered(
            &Trigger::is_dealt_damage_by_each_source(Subject::This, true)
                .until(Duration::UntilYourNextTurn),
        )
        .effect(&destroy(that_card())),
    ])
    .card()
    .creating(&[&ASSASSIN]);
