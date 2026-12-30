// Generated from the card store by `just card header`: notes go below the end marker.
//! Taigam, Ojutai Master {2}{W}{U}
//! Legendary Creature — Human Monk, 3/4
//!
//! Instant, sorcery, and Dragon spells you control can't be countered.
//! Whenever you cast an instant or sorcery spell from your hand, if Taigam attacked this turn, that
//! spell gains rebound. (Exile the spell as it resolves. At the beginning of your next upkeep, you
//! may cast that card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const INSTANT_SORCERY_OR_DRAGON: Filter =
    Filter::AnyOf(&[instant_or_sorcery(), Filter::Subtype(Subtype::Dragon)]);

pub static CARD: CardDef = Printed::TaigamOjutaiMaster
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                filter: INSTANT_SORCERY_OR_DRAGON,
            }),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts_from(
            Players::You,
            instant_or_sorcery(),
            Zone::Hand,
        ))
        .only_if(&Condition::Is(Objects::This, Filter::AttackedThisTurn))
        .effect(&Effect::OnStack(StackEffect::GainsRebound(
            Objects::TriggeredOn,
        ))),
    ])
    .wordings(&[Wording::of(0).says_and_spells()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TAIGAM: &str = Card::TaigamOjutaiMaster;
    const BOLT: &str = Card::LightningBolt;
    const COUNTER: &str = Card::Counterspell;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a spell cast after Taigam attacked can't be countered and rebounds")
            .interaction(&[BOLT])
            .battlefield(P0, &[TAIGAM, Card::Mountain])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[BOLT])
            .hand(P1, &[COUNTER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TAIGAM),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                ME.passes(),
                THEM.casts(COUNTER),
                Resolve,
                ME.has(Zone::Exile, BOLT, 1),
                THEM.life(14),
            ]),
        Scenario::new("a spell cast before Taigam attacked does not rebound")
            .interaction(&[BOLT])
            .battlefield(P0, &[TAIGAM, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, BOLT, 1),
            ]),
    ];
}
