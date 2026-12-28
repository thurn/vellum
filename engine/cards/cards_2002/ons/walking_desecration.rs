// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Desecration {2}{B}
//! Creature — Zombie, 1/1
//!
//! {B}, {T}: Creatures of the creature type of your choice attack this turn if able.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN_MUST_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Chosen(ChosenKind::CreatureType),
    ]))),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::WalkingDesecration
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP])).effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            change_rule(&CHOSEN_MUST_ATTACK, Duration::EndOfTurn),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Walking Desecration makes only creatures of the chosen type attack")
                .interaction(&[Card::RagingGoblin, Card::LlanowarElves])
                .battlefield(P0, &[Card::Swamp, Card::WalkingDesecration])
                .hand(P0, &[Card::Swamp])
                .battlefield(P1, &[Card::RagingGoblin, Card::LlanowarElves])
                .actions(&[
                    ME.passes(),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::Upkeep),
                    THEM.passes(),
                    ME.activates(Card::WalkingDesecration, 0),
                    Resolve,
                    ME.chooses_named("Goblin"),
                    THEM.passes(),
                    // No "Done" beside the two creatures: the Goblin has to attack.
                    THEM.deciding(DecisionKind::Attacker, 2),
                    THEM.attacks_with(Card::RagingGoblin),
                    // Now the Elves may be left behind.
                    THEM.done_attacking(),
                    THEM.tapped(Card::RagingGoblin, 1),
                    THEM.tapped(Card::LlanowarElves, 0),
                ]),
        ];
}
