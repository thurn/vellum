// Generated from the card store by `just card header`: notes go below the end marker.
//! Valleymaker {5}{R/G}
//! Creature — Giant Shaman, 5/5
//!
//! {T}, Sacrifice a Mountain: This creature deals 3 damage to target creature.
//! {T}, Sacrifice a Forest: Choose a player. That player adds {G}{G}{G}.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Valleymaker
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Mountain)),
        ]))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        }),
        Ability::mana_for_chosen_player(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Forest)),
            ]),
            ManaSet {
                amount: 3,
                ..ManaSet::one(ManaColor::Green)
            },
            &sequence(&[
                choose_value(you(), ChosenKind::Player),
                Effect::Mana(ManaGain::OfKind {
                    player: Players::Chosen,
                    kind: ManaColor::Green,
                    amount: Amount::Fixed(3),
                    spent_only: None,
                }),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAKER: &str = Card::Valleymaker;

    pub const SCENARIOS: &[Scenario] = &[
        // It is a mana ability, so it resolves at once without the stack, and the player who
        // activated it says who gets the mana. The second Valleymaker keeps P0's priority open.
        Scenario::new("the chosen opponent, not its controller, gets the three green mana")
            .battlefield(P0, &[MAKER, MAKER, Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(MAKER, 1),
                ME.chooses_player(THEM),
                stack(0),
                THEM.mana(ManaColor::Green, 3),
                ME.mana(ManaColor::Green, 0),
                ME.tapped(MAKER, 1),
                ME.has(Zone::Graveyard, Card::Forest, 1),
            ]),
        Scenario::new("its controller may choose themselves")
            .battlefield(P0, &[MAKER, MAKER, Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(MAKER, 1),
                ME.chooses_player(ME),
                stack(0),
                ME.mana(ManaColor::Green, 3),
                THEM.mana(ManaColor::Green, 0),
            ]),
        Scenario::new("its controller activates it to pay for a spell")
            .battlefield(P0, &[MAKER, Card::Forest])
            .hand(P0, &[Prop::GreenCreature])
            .actions(&[
                // The Forest could be tapped for its own mana first.
                ME.casts(Prop::GreenCreature),
                ME.chooses(DecisionKind::PaymentPlan, MAKER),
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.mana(ManaColor::Green, 1),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
