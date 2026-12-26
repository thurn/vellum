// Generated from the card store by `just card header`: notes go below the end marker.
//! Kheru Lich Lord {3}{B}{G}{U}
//! Creature — Zombie Wizard, 4/4
//!
//! At the beginning of your upkeep, you may pay {2}{B}. If you do, return a creature card at random
//! from your graveyard to the battlefield. It gains flying, trample, and haste. Exile that card at
//! the beginning of your next end step. If it would leave the battlefield, exile it instead of
//! putting it anywhere else.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURN_AT_RANDOM: Effect = sequence(&[
    choose_at_random(cards_in(Zone::Graveyard, &you(), creature())),
    return_to_battlefield(those()),
    modify(
        those(),
        &[Modification::AddKeywords(
            Keywords::FLYING
                .union(Keywords::TRAMPLE)
                .union(Keywords::HASTE),
        )],
        Duration::Indefinite,
    ),
    delay_with(1, those()),
    exile_instead_if_it_leaves(those()),
]);

pub static CARD: CardDef = Printed::KheruLichLord
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{2}{B}")),
            if_then(if_you_do(), &RETURN_AT_RANDOM),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&exile(carried_object())),
    ])
    .card();
