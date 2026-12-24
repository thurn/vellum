// Generated from the card store by `just card header`: notes go below the end marker.
//! Calamity, Galloping Inferno {4}{R}{R}
//! Legendary Creature — Horse Mount, 4/6
//!
//! Haste
//! Whenever Calamity attacks while saddled, choose a nonlegendary creature that saddled it this
//! turn and create a tapped and attacking token that's a copy of it. Sacrifice that token at the
//! beginning of the next end step. Repeat this process once.
//! Saddle 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Nonlegendary creature that saddled it this turn", chosen anew each time.
const RIDER: Objects = permanents(Filter::All(&[
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    creature(),
    Filter::CrewedOrSaddledThisThisTurn,
]));

/// "Choose a nonlegendary creature that saddled it this turn and create a tapped and attacking
/// token that's a copy of it. Sacrifice that token at the beginning of the next end step."
static GALLOP: Effect = sequence(&[
    choose(you(), RIDER, Prompt::new(Purpose::Choose).most(1)),
    create_copies_arriving(
        you(),
        those(),
        Amount::Fixed(1),
        None,
        &Arrival::attacking(each_opponent()),
    ),
    delay_with(2, those()),
]);

pub static CARD: CardDef = Printed::CalamityGallopingInferno
    .keywords(Keywords::HASTE)
    .abilities(&[
        Trigger::ATTACKS
            .while_(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&do_times(&Amount::Fixed(2), &GALLOP)),
        Ability::saddle(1),
        // "Sacrifice that token at the beginning of the next end step."
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
