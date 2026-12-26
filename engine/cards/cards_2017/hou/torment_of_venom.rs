// Generated from the card store by `just card header`: notes go below the end marker.
//! Torment of Venom {2}{B}{B}
//! Instant
//!
//! Put three -1/-1 counters on target creature. Its controller loses 3 life unless they sacrifice
//! another nonland permanent of their choice or discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANOTHER_NONLAND: Filter = Filter::All(&[nonland(), Filter::Not(&Filter::OneOf(&target()))]);
static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(ANOTHER_NONLAND)];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];
static LOSE: Effect = lose_life(controller_of(target()), 3);

pub static CARD: CardDef = Printed::TormentOfVenom
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::MinusOne, 3),
            Effect::Unless {
                effect: &LOSE,
                player: controller_of(target()),
                cost: Cost::of_parts(&EITHER_PART),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TORMENT: &str = Card::TormentOfVenom;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the target can't be the permanent that its controller sacrifices")
            .battlefield(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Prop::GreenWhiteCreature, Card::Plains])
            .hand(P0, &[TORMENT])
            .actions(&[
                ME.casts(TORMENT),
                Resolve,
                THEM.life(17),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                THEM.controls(Card::Plains, 1),
            ]),
        Scenario::new("another nonland permanent can be sacrificed in place of the life")
            .battlefield(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Prop::GreenWhiteCreature, Prop::Equipment])
            .hand(P0, &[TORMENT])
            .actions(&[
                ME.casts(TORMENT),
                Resolve,
                THEM.picks_up_to(Prop::Equipment),
                THEM.life(20),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                THEM.has(Zone::Graveyard, Prop::Equipment, 1),
            ]),
    ];
}
