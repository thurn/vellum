// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireflux Squad {3}{R}
//! Creature — Human Soldier, 4/3
//!
//! Haste
//! Whenever this creature attacks, you may exile another target attacking creature you control. If
//! you do, reveal cards from the top of your library until you reveal a creature card. Put that
//! card onto the battlefield tapped and attacking and the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_ATTACKER: TargetSpec =
    TargetSpec::permanent(Filter::All(&[creature(), yours(), Filter::Attacking])).other();

pub static CARD: CardDef = Printed::FirefluxSquad
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&ANOTHER_ATTACKER)
        .effect(&sequence(&[
            may(you(), &exile(target())),
            if_then(
                if_you_do(),
                &Effect::RevealUntil {
                    player: you(),
                    filter: creature(),
                    then: Some(&Revealed::new(
                        PutTo::BattlefieldAttacking,
                        LibraryRest::Bottom(LibraryOrder::Random),
                    )),
                },
            ),
        ]))])
    .card();
