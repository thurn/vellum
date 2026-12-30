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
// Provisional (rulings, ui): `just set debt` says what is left to settle.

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

const LOOK: Effect = dig_looking(
    you(),
    Amount::Power(Objects::This),
    Taken::Choose(&PERMANENT),
    LibraryRest::Bottom(LibraryOrder::Random),
);

/// Printed below backup, so backup grants it (`backup_effects`' grants index `Face::grants`).
const ATTACK: Ability = whenever_attacks(&LOOK);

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

    const WURM: &str = Card::EmergentWoodwurm;
    /// A 2/2 that gets three counters and so looks at five cards.
    const BEAR: &str = Prop::GreenCreature;
    const FOUND: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("backup grants the attack trigger, reading that creature's power")
                .interaction(&[FOUND])
                .hand(P0, &[WURM])
                .battlefield(
                    P0,
                    &[
                        BEAR,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .library(
                    P0,
                    &[
                        Prop::Instant,
                        Prop::Instant,
                        Prop::Instant,
                        Prop::Instant,
                        FOUND,
                    ],
                )
                .actions(&[
                    ME.casts(WURM),
                    Resolve,
                    ME.targets(BEAR),
                    Resolve,
                    ME.pt(BEAR, 5, 5),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BEAR),
                    ME.yes(),
                    ME.controls(FOUND, 1),
                ]),
        ];
}
