// Generated from the card store by `just card header`: notes go below the end marker.
//! Custodi Soulcaller {1}{W}{W}
//! Creature — Human Cleric, 1/2
//!
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
//! Whenever this creature attacks, return target creature card with mana value X or less from your
//! graveyard to the battlefield, where X is the number of players you attacked this combat.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RETURNED: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    creature(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::PlayersAttacked),
    ),
    yours(),
]));

pub static CARD: CardDef = Printed::CustodiSoulcaller
    .abilities(&[
        Ability::MELEE,
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .target(&RETURNED)
            .effect(&return_to_battlefield(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SOULCALLER: &str = Card::CustodiSoulcaller;
    /// The third player.
    const OTHER: Player = Player(P2);

    const fn at(defender: Player) -> Action {
        ME.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        // X is 2: either creature that costs two may come back, and the Flier, which costs three, is no target.
        Scenario::new("attacking two players returns a creature card with mana value 2")
            .seats(3)
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[SOULCALLER, Prop::GreenCreature])
            .graveyard(P0, &[Prop::Vanilla, Prop::GreenCreature, Prop::Flier])
            .actions(&[
                ME.attacks_with(SOULCALLER),
                at(THEM),
                ME.attacks_with(Prop::GreenCreature),
                at(OTHER),
                Action::order_trigger(P0, SOULCALLER, 1),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
                ME.pt(SOULCALLER, 3, 4),
            ]),
        // X is 1, however many creatures attack the player.
        Scenario::new("attacking one player with two creatures returns nothing that costs two")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[SOULCALLER, Prop::GreenCreature])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(SOULCALLER),
                ME.attacks_with(Prop::GreenCreature),
                Action::order_trigger(P0, SOULCALLER, 0),
                stack(1),
                Resolve,
                ME.pt(SOULCALLER, 2, 3),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
