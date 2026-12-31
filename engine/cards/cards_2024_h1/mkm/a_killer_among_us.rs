// Generated from the card store by `just card header`: notes go below the end marker.
//! A Killer Among Us {4}{G}
//! Enchantment
//!
//! When this enchantment enters, create a 1/1 white Human creature token, a 1/1 blue Merfolk
//! creature token, and a 1/1 red Goblin creature token. Then secretly choose Human, Merfolk, or
//! Goblin.
//! Sacrifice this enchantment, Reveal the creature type you chose: If target attacking creature
//! token is the chosen type, put three +1/+1 counters on it and it gains deathtouch until end of
//! turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN: CardDef = Token::HumanToken.card();
static MERFOLK: CardDef = Token::MerfolkToken.card();
static GOBLIN: CardDef = Token::GoblinToken.card();

const ATTACKING_CREATURE_TOKEN: Filter =
    Filter::All(&[Filter::Attacking, creature(), Filter::Token]);

pub static CARD: CardDef = Printed::AKillerAmongUs
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens_together(you(), &[(&HUMAN, 1), (&MERFOLK, 1), (&GOBLIN, 1)]),
            Effect::Choice(ChoiceEffect::ChooseSecretly {
                kind: ChosenKind::CreatureType,
                among: &[Subtype::Human, Subtype::Merfolk, Subtype::Goblin],
            }),
        ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::SACRIFICE,
            CostPart::REVEAL_CHOICE,
        ]))
        .target(&TargetSpec::permanent(ATTACKING_CREATURE_TOKEN))
        .effect(&if_then(
            Condition::Is(target(), Filter::Chosen(ChosenKind::CreatureType)),
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 3),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
            ]),
        )),
    ])
    .card()
    .creating(&[&HUMAN, &MERFOLK, &GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KILLER: &str = Card::AKillerAmongUs;
    const HUMAN: &str = "Human Token";
    const GOBLIN: &str = "Goblin Token";
    const SOLDIER: &str = "Human Soldier Token";
    const STEAL: &str = Card::StealEnchantment;
    const NEXUS: &str = Card::MaskwoodNexus;

    pub const SCENARIOS: &[Scenario] = &[
        // Each copy remembers its own type: one gives its counters to a Human, one to a Goblin.
        Scenario::new("two copies of A Killer Among Us keep different chosen types")
            .battlefield(P0, &[Card::Forest; 10])
            .hand(P0, &[KILLER, KILLER])
            .library(P0, &[Card::Forest; 3])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(KILLER),
                Resolve,
                Resolve,
                ME.chooses_named("Human"),
                ME.casts(KILLER),
                Resolve,
                Resolve,
                ME.chooses_named("Goblin"),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HUMAN),
                ME.attacks_with(GOBLIN),
                ME.done_attacking(),
                ME.activates(KILLER, 1),
                ME.targets(HUMAN),
                Resolve,
                ME.token_pt(HUMAN, 4, 4),
                ME.activates(KILLER, 1),
                ME.targets(GOBLIN),
                Resolve,
                ME.token_pt(GOBLIN, 4, 4),
            ]),
        // The target may be a token that another card made, and an opponent's.
        Scenario::new("an opponent's attacking token of the chosen type gets the counters")
            .interaction(&[Card::TrynnChampionOfFreedom])
            .battlefield(P0, &[Card::Forest; 5])
            .hand(P0, &[KILLER])
            .library(P0, &[Card::Forest; 3])
            .permanents(
                P1,
                &[
                    Permanent::new(Card::TrynnChampionOfFreedom),
                    Permanent::token(SOLDIER),
                ],
            )
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(KILLER),
                Resolve,
                Resolve,
                ME.chooses_named("Human"),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(SOLDIER),
                THEM.done_attacking(),
                ME.activates(KILLER, 1),
                THEM.token_pt(SOLDIER, 4, 4),
                ME.has(Zone::Graveyard, KILLER, 1),
            ]),
        // The ability may target a token of another type, which then gets nothing.
        Scenario::new("an attacking token that isn't the chosen type is a legal target")
            .battlefield(P0, &[Card::Forest; 5])
            .hand(P0, &[KILLER])
            .library(P0, &[Card::Forest; 3])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(KILLER),
                Resolve,
                Resolve,
                ME.chooses_named("Goblin"),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HUMAN),
                ME.done_attacking(),
                ME.activates(KILLER, 1),
                Resolve,
                ME.token_pt(HUMAN, 1, 1),
                ME.has(Zone::Graveyard, KILLER, 1),
            ]),
        // Under Maskwood Nexus a Human token is every creature type, so it is a Goblin too.
        Scenario::new("Maskwood Nexus makes a Human token the chosen Goblin")
            .interaction(&[NEXUS])
            .battlefield(
                P0,
                &[
                    NEXUS,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[KILLER])
            .library(P0, &[Card::Forest; 3])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(KILLER),
                Resolve,
                Resolve,
                ME.chooses_named("Goblin"),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HUMAN),
                ME.done_attacking(),
                ME.activates(KILLER, 1),
                Resolve,
                ME.token_pt(HUMAN, 4, 4),
            ]),
        // The player who took the enchantment never chose a type, so can't pay the cost. The
        // player who chose it can again once it is theirs.
        Scenario::new("a player who steals A Killer Among Us can't reveal its chosen type")
            .interaction(&[STEAL, Card::Disenchant])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[KILLER, Card::Disenchant])
            .library(P0, &[Card::Forest; 3])
            // The flash creature gives the thief a reason to have priority.
            .battlefield(
                P1,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P1, &[STEAL, Prop::FlashCreature])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(KILLER),
                Resolve,
                Resolve,
                ME.chooses_named("Human"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(STEAL),
                Resolve,
                THEM.controls(KILLER, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(HUMAN),
                ME.done_attacking(),
                ME.can_activate(KILLER, false),
                ME.passes(),
                THEM.can_activate(KILLER, false),
                THEM.passes(),
                advance_to(3, TurnStep::PostcombatMain),
                ME.casts(Card::Disenchant),
                ME.targets(STEAL),
                Resolve,
                ME.controls(KILLER, 1),
                advance_to(5, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(HUMAN),
                ME.done_attacking(),
                ME.can_activate(KILLER, true),
            ]),
    ];
}
