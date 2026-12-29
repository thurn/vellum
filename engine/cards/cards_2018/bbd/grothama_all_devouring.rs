// Generated from the card store by `just card header`: notes go below the end marker.
//! Grothama, All-Devouring {3}{G}{G}
//! Legendary Creature — Wurm, 10/8
//!
//! Other creatures have "Whenever this creature attacks, you may have it fight Grothama,
//! All-Devouring."
//! When Grothama leaves the battlefield, each player draws cards equal to the amount of damage
//! dealt to Grothama this turn by sources they controlled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRANTED_FIGHT: Ability = whenever_attacks(&may(you(), &fight(this(), Objects::Granter)));

pub static CARD: CardDef = Printed::GrothamaAllDevouring
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&for_each_player(
            each_player(),
            &Effect::Draw {
                player: that_player(),
                count: Amount::DamageTakenFromThisTurn {
                    victim: &Objects::This,
                    by: that_player(),
                },
            },
        )),
    ])
    .grants(&[GRANTED_FIGHT])
    .card();
