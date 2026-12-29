// Generated from the card store by `just card header`: notes go below the end marker.
//! Nalathni Dragon {2}{R}{R}
//! Creature — Dragon, 1/1
//!
//! Flying; banding (Any creatures with banding, and up to one without, can attack in a band. Bands
//! are blocked as a group. If any creatures with banding you control are blocking or being blocked
//! by a creature, you divide that creature's combat damage, not its controller, among any of the
//! creatures it's being blocked by or is blocking.)
//! {R}: This creature gets +1/+0 until end of turn. If this ability has been activated four or more
//! times this turn, sacrifice this creature at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NalathniDragon
    .keywords(Keywords::BANDING.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            if_then(
                Condition::ActivatedAtLeastThisTurn(4),
                &delay_with(1, this()),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
