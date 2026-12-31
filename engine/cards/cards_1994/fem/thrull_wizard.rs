// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrull Wizard {2}{B}
//! Creature — Thrull Wizard, 1/1
//!
//! {1}{B}: Counter target black spell unless that spell's controller pays {B} or {3}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "{B} or {3}".
const B_OR_3: Cost = Cost::part(&CostPart::OneOf(&[
    Cost::mana(mana("{B}")),
    Cost::mana(mana("{3}")),
]));

pub static CARD: CardDef = Printed::ThrullWizard
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Colors(Colors::BLACK),
        ))
        .effect(&unless(&counter(target()), its_controller(), B_OR_3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WIZARD: &str = Card::ThrullWizard;
    const SPELL: &str = Prop::FlashCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A second Thrull Wizard activation asks for another payment")
                .hand(P0, &[SPELL])
                .battlefield(
                    P0,
                    &[
                        WIZARD,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .actions(&[
                    ME.casts(SPELL),
                    ME.activates(WIZARD, 0),
                    ME.activates(WIZARD, 0),
                    Resolve,
                    ME.chooses_number(0),
                    stack(2),
                    Resolve,
                    stack(0),
                    ME.has(Zone::Graveyard, SPELL, 1),
                ]),
        ];
}
