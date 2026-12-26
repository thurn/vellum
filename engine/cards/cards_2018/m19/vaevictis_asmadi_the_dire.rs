// Generated from the card store by `just card header`: notes go below the end marker.
//! Vaevictis Asmadi, the Dire {3}{B}{R}{G}
//! Legendary Creature — Elder Dragon, 6/6
//!
//! Flying
//! Whenever Vaevictis Asmadi attacks, for each player, choose target permanent that player
//! controls. Those players sacrifice those permanents. Each player who sacrificed a permanent this
//! way reveals the top card of their library, then puts it onto the battlefield if it's a permanent
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const A_PERMANENT_CARD: Filter = Filter::Types(Types::PERMANENT);

pub static CARD: CardDef = Printed::VaevictisAsmadiTheDire
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        sacrifice(target()),
        reveal(top_of_library(&Players::SacrificedThisWay, 1)),
        put_onto_battlefield(&onto_battlefield(matching(
            &Objects::Those,
            A_PERMANENT_CARD,
        ))),
    ]))
    .target(&TargetSpec::permanent(Filter::Any).one_for_each_player())])
    .card();
