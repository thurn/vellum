// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra's Emissary {4}{W}{W}{W}
//! Creature — Angel, 7/7
//!
//! Flying
//! As this creature enters, choose a card type.
//! You and creatures you control have protection from the chosen card type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN_CARD_TYPE: Filter = Filter::Chosen(ChosenKind::CardType);

pub static CARD: CardDef = Printed::SerrasEmissary
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardType)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayerProtection(Protection::From(&CHOSEN_CARD_TYPE)),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &CHOSEN_CARD_TYPE,
            ))],
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EMISSARY: &str = Card::SerrasEmissary;
    const PYROCLASM: &str = Card::Pyroclasm;
    const RIFT: &str = Card::FlameRift;
    const SPIKE: &str = Card::LavaSpike;

    /// P0 casts Serra's Emissary with seven Plains; P1 has two Mountains.
    const fn emissary_cast(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Plains; 7])
            .hand(P0, &[EMISSARY])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Prop::Vanilla])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Plains; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // [CR 702.16e]: damage from a source of the chosen type is prevented. Flame Rift, a
        // sorcery, deals 4 damage to each player, and only P1 takes it.
        //
        // [CR 702.16e]: https://yawgatog.com/resources/magic-rules/#R70216e
        emissary_cast("a sorcery deals no damage to you once sorcery is chosen")
            .interaction(&[RIFT])
            .hand(P1, &[RIFT])
            .actions(&[
                ME.casts(EMISSARY),
                Resolve,
                ME.chooses_named("Sorcery"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(RIFT),
                Resolve,
                ME.life(20),
                THEM.life(16),
            ]),
        // The creatures you control have it too: Pyroclasm, a sorcery, deals 2 damage to each
        // creature, and only P1's dies.
        emissary_cast("a sorcery deals no damage to your creatures once sorcery is chosen")
            .interaction(&[PYROCLASM])
            .permanents(P0, &[Permanent::new(Prop::Vanilla).sick()])
            .hand(P1, &[PYROCLASM])
            .actions(&[
                ME.casts(EMISSARY),
                Resolve,
                ME.chooses_named("Sorcery"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(PYROCLASM),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        // Protection doesn't stop an attack, only the damage of the creature that attacks.
        emissary_cast("an unblocked creature deals no damage to you once creature is chosen")
            .actions(&[
                ME.casts(EMISSARY),
                Resolve,
                ME.chooses_named("Creature"),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(20),
            ]),
        // [CR 702.16b]: only a spell of the chosen type is stopped from targeting you, so with
        // creature chosen Lava Spike, a sorcery, targets you and deals its damage.
        //
        // [CR 702.16b]: https://yawgatog.com/resources/magic-rules/#R70216b
        emissary_cast("a sorcery still targets you once creature is chosen")
            .interaction(&[SPIKE])
            .hand(P1, &[SPIKE])
            .actions(&[
                ME.casts(EMISSARY),
                Resolve,
                ME.chooses_named("Creature"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(SPIKE),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
            ]),
    ];
}
