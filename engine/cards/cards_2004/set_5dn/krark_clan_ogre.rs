// Generated from the card store by `just card header`: notes go below the end marker.
//! Krark-Clan Ogre {3}{R}{R}
//! Creature — Ogre, 3/3
//!
//! {R}, Sacrifice an artifact: Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 529fbaeb6756, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrarkClanOgre
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
    ))
    .target(&TargetSpec::creature())
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(target()),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();
