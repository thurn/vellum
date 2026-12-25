// Generated from the card store by `just card header`: notes go below the end marker.
//! Hamlet Vanguard {2}{G}
//! Creature — Human Warrior, 1/1
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! This creature enters with two +1/+1 counters on it for each other nontoken Human you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HamletVanguard
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Times(
                2,
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Not(&Filter::Token),
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                ])))),
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::HUMAN_TOKEN;

    const VANGUARD: &str = Card::HamletVanguard;
    /// A Human Soldier.
    const SOLDIER: &str = Card::EliteVanguard;
    /// A Construct that makes Human tokens.
    const PUPPET: &str = Card::InquisitivePuppet;
    /// A Human Cleric.
    const THEIR_HUMAN: &str = Card::MotherOfRunes;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hamlet Vanguard counts only your other nontoken Humans as it enters")
                .interaction(&[SOLDIER, THEIR_HUMAN, PUPPET])
                .battlefield(
                    P0,
                    &[
                        SOLDIER,
                        PUPPET,
                        Prop::GreenCreature,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .permanents(P0, &[Permanent::token(HUMAN_TOKEN)])
                .battlefield(P1, &[THEIR_HUMAN])
                .hand(P0, &[VANGUARD])
                .actions(&[
                    ME.casts(VANGUARD),
                    Resolve,
                    ME.counters(VANGUARD, CounterKind::PlusOne, 2),
                    ME.pt(VANGUARD, 3, 3),
                ]),
        ];
}
