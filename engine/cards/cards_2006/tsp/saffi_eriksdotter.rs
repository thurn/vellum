// Generated from the card store by `just card header`: notes go below the end marker.
//! Saffi Eriksdotter {G}{W}
//! Legendary Creature — Human Scout, 2/2
//!
//! Sacrifice Saffi Eriksdotter: When target creature is put into your graveyard this turn, return
//! that card to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaffiEriksdotter
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&delay_with(1, target())),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::You)
            .until(Duration::EndOfTurn),
        )
        .effect(&return_to_battlefield(that_card())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::SaffiEriksdotter;
    const BEARS: &str = Prop::Vanilla;

    const SACRIFICED: Scenario = Scenario::setup()
        .interaction(&[Card::Murder])
        .battlefield(P0, &[SELF, Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P0, &[Card::Murder]);

    pub const SCENARIOS: &[Scenario] = &[
        SACRIFICED
            .titled("your creature dies this turn and its card returns to the battlefield")
            .battlefield(P0, &[SELF, BEARS, Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(SELF, 0),
                ME.targets(BEARS),
                Resolve,
                ME.casts(Card::Murder),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Graveyard, BEARS, 0),
                ME.has(Zone::Graveyard, SELF, 1),
            ]),
        SACRIFICED
            .titled("a creature put into an opponent's graveyard does not return")
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(SELF, 0),
                ME.targets(BEARS),
                Resolve,
                ME.casts(Card::Murder),
                Resolve,
                stack(0),
                THEM.controls(BEARS, 0),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
