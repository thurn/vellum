// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghired's Belligerence {X}{R}{R}
//! Sorcery
//!
//! Ghired's Belligerence deals X damage divided as you choose among any number of target creatures.
//! Whenever a creature dealt damage this way dies this turn, populate. (Create a token that's a
//! copy of a creature token you control.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhiredsBelligerence
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to_x(TargetKind::Permanent, creature()))
            // `Those` are the creatures that were dealt damage.
            .effect(&sequence(&[deal_x_divided(), delay_with(1, those())])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(creature()),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&populate()),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GHIRED: &str = Card::GhiredsBelligerence;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each creature that dies after being dealt damage populates once")
                .interaction(&[Card::DragonFodder])
                .hand(P0, &[GHIRED, Card::DragonFodder])
                .battlefield(P0, &[Card::Mountain; 8])
                .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
                .actions(&[
                    ME.casts(Card::DragonFodder),
                    Resolve,
                    ME.casts(GHIRED),
                    ME.x(4),
                    ME.target_count(2),
                    ME.targets(Prop::GreenCreature),
                    ME.targets(Prop::Vanilla),
                    ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
                    Resolve,
                    ME.has(Zone::Graveyard, Prop::Vanilla, 0),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                    Resolve,
                    Resolve,
                    ME.controls("Goblin Token", 4),
                ]),
        ];
}
