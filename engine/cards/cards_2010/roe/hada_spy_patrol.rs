// Generated from the card store by `just card header`: notes go below the end marker.
//! Hada Spy Patrol {1}{U}
//! Creature — Human Rogue, 1/1
//!
//! Level up {2}{U} ({2}{U}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-2
//! 2/2
//! This creature can't be blocked.
//! LEVEL 3+
//! 3/3
//! Shroud (This creature can't be the target of spells or abilities.)
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 7be5590e9eb1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HadaSpyPatrol
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{2}{U}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 2>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::grant(0),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<3>(&[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::SHROUD),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
