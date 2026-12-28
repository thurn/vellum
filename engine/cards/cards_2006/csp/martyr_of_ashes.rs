// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr of Ashes {R}
//! Creature — Human Shaman, 1/1
//!
//! {2}, Reveal X red cards from your hand, Sacrifice this creature: This creature deals X damage to
//! each creature without flying.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrOfAshes
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::reveal_x(Filter::Colors(Colors::RED)),
            CostPart::SACRIFICE,
        ],
    ))
    .effect(&Effect::DealDamage {
        amount: Amount::X,
        to: Recipients::Permanents(permanents(Filter::All(&[
            creature(),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASHES: &str = Card::MartyrOfAshes;
    const ELK: &str = Prop::Vanilla;
    const FLIER: &str = Prop::Flier;
    const GUIDE: &str = Card::SimianSpiritGuide;

    pub const SCENARIOS: &[Scenario] = &[
        // The red cards limit X, and they stay in the hand.
        Scenario::new("Martyr of Ashes reveals two of three red cards for 2 damage")
            .battlefield(P0, &[ASHES, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature, FLIER])
            .hand(P0, &[ASHES, ASHES, ASHES, ELK])
            .actions(&[
                ME.activates(ASHES, 0),
                ME.deciding(DecisionKind::X, 4),
                ME.x(2),
                ME.has(Zone::Hand, ASHES, 3),
                ME.has(Zone::Graveyard, ASHES, 1),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.controls(Prop::GreenWhiteCreature, 1),
                THEM.controls(FLIER, 1),
                ME.has(Zone::Hand, ASHES, 3),
            ]),
        Scenario::new("Martyr of Ashes can be sacrificed for an X of 0 with no red card")
            .battlefield(P0, &[ASHES, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[ELK])
            .hand(P0, &[ELK])
            .actions(&[
                ME.activates(ASHES, 0),
                ME.has(Zone::Graveyard, ASHES, 1),
                Resolve,
                THEM.controls(ELK, 1),
            ]),
        Scenario::new("Martyr of Ashes with an X of 1 lets a creature with toughness 2 live")
            .battlefield(P0, &[ASHES, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[ELK, Prop::GreenCreature])
            .hand(P0, &[ASHES])
            .actions(&[
                ME.activates(ASHES, 0),
                ME.x(1),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        // Mana abilities are activated before the cost is paid (CR 601.2g), so the red card that
        // pays {R} is not there to be revealed: X is 1 at most.
        Scenario::new("Martyr of Ashes can't reveal the card exiled for its mana")
            .interaction(&[GUIDE])
            .battlefield(P0, &[ASHES, Card::Mountain])
            .battlefield(P1, &[ELK])
            .hand(P0, &[GUIDE, ASHES])
            .actions(&[
                ME.activates(ASHES, 0),
                ME.deciding(DecisionKind::X, 2),
                ME.x(1),
                ME.has(Zone::Exile, GUIDE, 1),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
            ]),
    ];
}
