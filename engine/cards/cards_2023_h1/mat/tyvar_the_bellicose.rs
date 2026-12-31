// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyvar the Bellicose {2}{B}{G}
//! Legendary Creature — Elf Warrior, 5/4
//!
//! Whenever one or more Elves you control attack, they gain deathtouch until end of turn.
//! Each creature you control has "Whenever a mana ability of this creature resolves, put a number
//! of +1/+1 counters on it equal to the amount of mana this creature produced. This ability
//! triggers only once each turn."
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TyvarTheBellicose
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Elf),
            Declared::ANY,
        ))
        .effect(&modify(
            Objects::Carried,
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::mana_ability_resolves(Subject::This))
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            })
            .triggers_once_each_turn(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TYVAR: &str = Card::TyvarTheBellicose;
    const PRIEST: &str = Card::PriestOfTitania;
    const ELF: &str = Card::LlanowarElves;
    const OGRE: &str = Card::TreasonousOgre;
    const BOLT: &str = Card::LightningBolt;
    const TREMORS: &str = Card::ImpactTremors;
    const PET: &str = Card::BloodPet;

    pub const SCENARIOS: &[Scenario] = &[
        // 2023-05-12: "If the mana ability that caused the granted triggered ability to trigger was
        // activated while casting a spell ..., the triggered ability will resolve ... before that
        // spell or ability."
        Scenario::new("a creature whose mana pays for a spell gets its counter before the spell")
            .interaction(&[ELF])
            .battlefield(P0, &[TYVAR, ELF, Card::Forest])
            .hand(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                stack(2),
                Resolve,
                ME.counters(ELF, CounterKind::PlusOne, 1),
                ME.counters(TYVAR, CounterKind::PlusOne, 0),
                stack(1),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("a creature gets a counter for each mana it produced")
            .interaction(&[PRIEST])
            .battlefield(P0, &[TYVAR, PRIEST])
            .hand(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.activates(PRIEST, 0),
                stack(1),
                Resolve,
                // Tyvar and the Priest are the Elves it counted.
                ME.counters(PRIEST, CounterKind::PlusOne, 2),
                ME.mana(ManaColor::Green, 2),
            ]),
        Scenario::new("a mana ability without {T} counts, and only once each turn")
            .interaction(&[OGRE, TREMORS])
            .battlefield(P0, &[TYVAR, OGRE])
            .hand(P0, &[TREMORS])
            .actions(&[
                // {1}{R}, paid with two activations of "Pay 3 life: Add {R}."
                ME.casts(TREMORS),
                stack(2),
                Resolve,
                ME.counters(OGRE, CounterKind::PlusOne, 1),
                ME.life(14),
            ]),
        // 2023-05-12: "If Tyvar leaves the battlefield and returns to the battlefield in the same
        // turn ..., the triggered ability granted by the new one is different than the triggered
        // ability granted by the old one."
        Scenario::new("a Tyvar that left and returned grants a new ability")
            .interaction(&[OGRE, BOLT, Card::Cloudshift])
            .battlefield(P0, &[TYVAR, OGRE, Card::Plains])
            .hand(P0, &[BOLT, BOLT, BOLT, Card::Cloudshift])
            .actions(&[
                // {R}, paid with "Pay 3 life: Add {R}."
                ME.casts(BOLT),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                Resolve,
                ME.counters(OGRE, CounterKind::PlusOne, 1),
                ME.casts(Card::Cloudshift),
                ME.targets(TYVAR),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                Resolve,
                ME.counters(OGRE, CounterKind::PlusOne, 2),
                // The new Tyvar's ability has triggered this turn too.
                ME.casts(BOLT),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                ME.counters(OGRE, CounterKind::PlusOne, 2),
                ME.life(11),
            ]),
        Scenario::new("a creature sacrificed for its mana no longer has the ability")
            .interaction(&[PET])
            .battlefield(P0, &[TYVAR, PET])
            .actions(&[
                ME.activates(PET, 0),
                stack(0),
                ME.has(Zone::Graveyard, PET, 1),
                ME.mana(ManaColor::Black, 1),
            ]),
        Scenario::new("an attacking Elf gains deathtouch")
            .interaction(&[PRIEST])
            .battlefield(P0, &[TYVAR, PRIEST])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PRIEST),
                ME.done_attacking(),
                advance_to(1, TurnStep::DeclareAttackers),
                stack(1),
                Resolve,
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::EndOfCombat),
                // The 1/1 Priest destroyed the 3/3 that blocked it.
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("a creature that is no Elf attacks without deathtouch")
            .battlefield(P0, &[TYVAR, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.controls(Prop::GreenWhiteCreature, 1),
            ]),
    ];
}
