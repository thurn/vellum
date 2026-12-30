// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Perdition {1}{B}
//! Creature — Human Warlock, 1/3
//!
//! When this creature dies, choose one. If you have exactly 13 life, you may choose both instead.
//! • You draw a card and you lose 1 life.
//! • Exile target opponent's graveyard. That player loses 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&sequence(&[draw(you(), 1), lose_life(you(), 1)]), &[]),
    Mode::new(
        &sequence(&[
            exile(graveyard_of(&target_player())),
            lose_life(target_player(), 1),
        ]),
        &[TargetSpec::opponent()],
    ),
])
.with_extra(&ExtraModes {
    condition: Condition::Compare(
        Amount::Life(Players::You),
        Comparison::Equal,
        Amount::Fixed(13),
    ),
    max: 2,
    optional: true,
});

pub static CARD: CardDef = Printed::DiscipleOfPerdition
    .abilities(&[Ability::triggered(&Trigger::DIES).choosing(&MODAL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DISCIPLE: &str = Card::DiscipleOfPerdition;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("At exactly thirteen life its controller may choose both modes")
                .interaction(&[BOLT])
                .life(P0, 13)
                .battlefield(P0, &[DISCIPLE, Card::Mountain])
                .hand(P0, &[BOLT])
                .graveyard(P1, &[Prop::Vanilla])
                .library(P0, &[Card::Island; 2])
                .actions(&[
                    ME.casts(BOLT),
                    ME.targets(DISCIPLE),
                    Resolve,
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    Resolve,
                    ME.life(12),
                    THEM.life(19),
                    ME.has_cards(Zone::Hand, 1),
                    THEM.has(Zone::Exile, Prop::Vanilla, 1),
                ]),
        ];
}
