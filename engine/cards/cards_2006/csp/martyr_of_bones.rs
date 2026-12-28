// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr of Bones {B}
//! Creature — Human Wizard, 1/1
//!
//! {1}, Reveal X black cards from your hand, Sacrifice this creature: Exile up to X target cards
//! from a single graveyard.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrOfBones
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::reveal_x(Filter::Colors(Colors::BLACK)),
            CostPart::SACRIFICE,
        ],
    ))
    .target(&TargetSpec::up_to_x(TargetKind::GraveyardCard, Filter::Any).same_owner())
    .effect(&exile(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BONES: &str = Card::MartyrOfBones;
    const ASSASSIN: &str = Prop::FlashCreature;
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // X is announced before the targets (CR 601.2b, CR 601.2c), and all of them lie in one
        // graveyard.
        Scenario::new("Martyr of Bones exiles two cards of one graveyard for two black cards")
            .battlefield(P0, &[BONES, Card::Swamp])
            .hand(P0, &[BONES, ASSASSIN])
            .graveyard(P0, &[ELK])
            .graveyard(P1, &[Card::Island, Card::Plains, Card::Forest])
            .actions(&[
                ME.activates(BONES, 0),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                ME.target_count(2),
                ME.targets(Card::Island),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Card::Forest),
                ME.picks(ASSASSIN),
                ME.has_cards(Zone::Hand, 2),
                Resolve,
                THEM.has(Zone::Exile, Card::Island, 1),
                THEM.has(Zone::Exile, Card::Forest, 1),
                THEM.has(Zone::Graveyard, Card::Plains, 1),
                ME.has(Zone::Graveyard, ELK, 1),
            ]),
        Scenario::new("Martyr of Bones may take fewer targets than X")
            .battlefield(P0, &[BONES, Card::Swamp])
            .hand(P0, &[BONES, ASSASSIN])
            .graveyard(P1, &[Card::Island, Card::Plains])
            .actions(&[
                ME.activates(BONES, 0),
                ME.x(2),
                ME.target_count(1),
                ME.targets(Card::Plains),
                ME.picks(ASSASSIN),
                Resolve,
                THEM.has(Zone::Exile, Card::Plains, 1),
                THEM.has(Zone::Graveyard, Card::Island, 1),
            ]),
    ];
}
