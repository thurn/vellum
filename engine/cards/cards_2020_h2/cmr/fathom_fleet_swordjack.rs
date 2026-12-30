// Generated from the card store by `just card header`: notes go below the end marker.
//! Fathom Fleet Swordjack {3}{R}
//! Creature — Orc Pirate, 4/3
//!
//! Whenever this creature attacks, it deals damage to the player or planeswalker it's attacking
//! equal to the number of artifacts you control.
//! Encore {5}{R} ({5}{R}, Exile this card from your graveyard: For each opponent, create a token
//! copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FathomFleetSwordjack
    .abilities(&[
        whenever_attacks(&Effect::DealDamage {
            to: Recipients::AttackedByThis,
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                yours(),
            ]))),
        }),
        Ability::encore(
            mana("{5}{R}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
