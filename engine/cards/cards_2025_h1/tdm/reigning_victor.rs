// Generated from the card store by `just card header`: notes go below the end marker.
//! Reigning Victor {2/R}{2/W}{2/B}
//! Creature — Orc Warrior, 3/3
//!
//! Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior
//! creature token. Sacrifice it at the beginning of the next end step.)
//! When this creature enters, target creature gets +1/+0 and gains indestructible until end of
//! turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::ReigningVictor
    .abilities(&[
        Ability::mobilize(&sequence(&Ability::mobilize_steps(
            Amount::Fixed(1),
            1,
            &WARRIOR,
        ))),
        Ability::mobilize_sacrifice(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&WARRIOR]);
