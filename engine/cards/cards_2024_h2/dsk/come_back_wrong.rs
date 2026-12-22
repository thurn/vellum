// Generated from the card store by `just card header`: notes go below the end marker.
//! Come Back Wrong {2}{B}
//! Sorcery
//!
//! Destroy target creature. If a creature card is put into a graveyard this way, return it to the
//! battlefield under your control. Sacrifice it at the beginning of your next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creature cards the destroy put into a graveyard, and no other card of a merged pile.
const PUT_INTO_GRAVEYARD: Objects = matching(
    &Objects::Those,
    Filter::All(&[Filter::InZone(Zone::Graveyard), creature()]),
);
const RETURNED: PutOnto = onto_battlefield_under(PUT_INTO_GRAVEYARD, Players::You);

pub static CARD: CardDef = Printed::ComeBackWrong
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                if_then(
                    Condition::Is(PUT_INTO_GRAVEYARD, creature()),
                    &sequence(&[put_onto_battlefield(&RETURNED), delay_with(1, those())]),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WRONG: &str = Card::ComeBackWrong;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Come Back Wrong steals the creature until your end step")
                .hand(P0, &[WRONG])
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(WRONG),
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                    THEM.controls(Prop::Vanilla, 0),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.controls(Prop::Vanilla, 0),
                ]),
        ];
}
