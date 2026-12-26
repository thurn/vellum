// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Forgotten Gods {1}{B}
//! Creature — Human Cleric, 1/2
//!
//! {T}, Sacrifice two other creatures: Any number of target players each lose 2 life and sacrifice
//! a creature of their choice. You add {B}{B} and draw a card. (Activate only as an instant.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TWO_OTHERS: CostPart = CostPart::Chosen(
    CostAction::Sacrifice,
    Chosen {
        zone: Zone::Battlefield,
        filter: creature(),
        other: true,
        measure: Measure::Count(2),
    },
);

pub static CARD: CardDef = Printed::PriestOfForgottenGods
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::TAP, TWO_OTHERS]))
            .target(&TargetSpec::player().range(0, u8::MAX))
            .effect(&sequence(&[
                lose_life(target_player(), 2),
                sacrifice_chosen(target_player(), creature(), 1),
                add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(2)),
                draw(you(), 1),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRIEST: &str = Card::PriestOfForgottenGods;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Priest of Forgotten Gods makes each of two targeted players lose life and sacrifice",
    )
    .battlefield(
        P0,
        &[PRIEST, Prop::Vanilla, Prop::Flier, Prop::GreenCreature],
    )
    .battlefield(P1, &[Prop::GreenWhiteCreature])
    .library(P0, &[Card::Swamp; 2])
    .actions(&[
        ME.activates(PRIEST, 0),
        ME.target_count(2),
        ME.targets_player(ME),
        ME.picks(Prop::Vanilla),
        ME.picks(Prop::Flier),
        Resolve,
        ME.picks(Prop::GreenCreature),
        ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
        THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
        ME.life(18),
        THEM.life(18),
        ME.has_cards(Zone::Hand, 1),
    ])];
}
