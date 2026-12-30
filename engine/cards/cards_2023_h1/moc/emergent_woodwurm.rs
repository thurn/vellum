// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergent Woodwurm {6}{G}
//! Creature — Wurm, 4/4
//!
//! Backup 3 (When this creature enters, put three +1/+1 counters on target creature. If that's
//! another creature, it gains the following ability until end of turn.)
//! Whenever this creature attacks, look at the top X cards of your library, where X is its power.
//! You may put a permanent card with mana value X or less from among them onto the battlefield. Put
//! the rest on the bottom of your library in a random order.
// End of the generated card header.

use crate::prelude::*;

/// "A permanent card with mana value X or less", X being the power of the creature the trigger is
/// on, which is the backup target when it is granted.
static PERMANENT: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        Filter::Types(Types::PERMANENT),
        Filter::stat(
            Stat::ManaValue,
            Comparison::AtMost,
            StatValue::Amount(&Amount::Power(Objects::This)),
        ),
    ]),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

/// Printed below backup, so backup grants it (`backup_effects`' grants index `Face::grants`).
const ATTACK: Ability = whenever_attacks(&dig_looking(
    you(),
    Amount::Power(Objects::This),
    Taken::Choose(&PERMANENT),
    LibraryRest::Bottom(LibraryOrder::Random),
));

pub static CARD: CardDef = Printed::EmergentWoodwurm
    .abilities(&[
        backup(&sequence(&backup_effects(3, &[Modification::grant(0)]))),
        ATTACK,
    ])
    .grants(&[ATTACK])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
