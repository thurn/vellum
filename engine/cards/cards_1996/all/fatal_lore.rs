// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatal Lore {2}{B}{B}
//! Sorcery
//!
//! An opponent chooses one —
//! • You draw three cards.
//! • You destroy up to two target creatures that player controls. They can't be regenerated. That
//! player draws up to three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::FatalLore
        .abilities(&[Ability::modal(&Modal::choose_one(&[
            Mode::new(&draw(you(), 3), &[]),
            Mode::new(
                &sequence(&[
                    destroy_without_regeneration(target()),
                    draw_up_to(Players::ModeChooser, 3),
                ]),
                &[TargetSpec::up_to(2, TargetKind::Permanent, creature())
                    .controlled_by_mode_chooser()],
            ),
        ]))
        .opponent_chooses_mode()])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LORE: &str = Card::FatalLore;

    /// A free creature spell in hand, so that its owner still has something to do afterwards and
    /// the turn doesn't go on to the opponent's draw step.
    const FREE: &str = Prop::ColorlessCreature;

    const READ: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P0, &[LORE, FREE])
        .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
        .library(
            P1,
            &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
        );

    pub const SCENARIOS: &[Scenario] = &[
        READ.titled("The opponent has the caster of Fatal Lore draw three cards")
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(LORE),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 3),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        READ.titled("Fatal Lore destroys two creatures of the opponent who then draws two cards")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature, Prop::Flier])
            .actions(&[
                ME.casts(LORE),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.target_count(2),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.chooses_number(2),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.has(Zone::Hand, Card::Forest, 2),
                ME.has(Zone::Hand, Card::Swamp, 0),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
