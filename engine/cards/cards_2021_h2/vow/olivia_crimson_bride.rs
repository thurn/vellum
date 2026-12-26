// Generated from the card store by `just card header`: notes go below the end marker.
//! Olivia, Crimson Bride {4}{B}{R}
//! Legendary Creature — Vampire Noble, 3/4
//!
//! Flying, haste
//! Whenever Olivia attacks, return target creature card from your graveyard to the battlefield
//! tapped and attacking. It gains "When you don't control a legendary Vampire, exile this
//! creature."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

/// "You don't control a legendary Vampire".
const NO_LEGENDARY_VAMPIRE: Condition = Condition::Not(&exists(&permanents(Filter::All(&[
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Subtype(Subtype::Vampire),
    yours(),
]))));

pub static CARD: CardDef = Printed::OliviaCrimsonBride
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            modify(those(), &[Modification::grant(0)], Duration::Indefinite),
        ]))])
    .grants(&[Ability::triggered(&Trigger::state(&NO_LEGENDARY_VAMPIRE)).effect(&exile(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OLIVIA: &str = Card::OliviaCrimsonBride;
    const ELK: &str = Prop::Vanilla;
    const ACT_OF_AGGRESSION: &str = Card::ActOfAggression;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Olivia, Crimson Bride returns a creature that attacks beside her")
            .battlefield(P0, &[OLIVIA])
            .graveyard(P0, &[ELK])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(OLIVIA),
                Resolve,
                ME.attacking(ELK, 1),
                ME.tapped(ELK, 1),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
                ME.controls(ELK, 1),
            ]),
        Scenario::new("The creature Olivia, Crimson Bride returned is exiled once she is gone")
            .battlefield(P0, &[OLIVIA])
            .graveyard(P0, &[ELK])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(OLIVIA),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(OLIVIA),
                Resolve,
                ME.has(Zone::Hand, OLIVIA, 1),
                stack(0),
                ME.has(Zone::Exile, ELK, 1),
            ]),
        // The ability that is on the stack is the creature's own, whoever controls it by then. The
        // spell P1 could still cast stops the game before the ability resolves.
        Scenario::new(
            "Olivia, Crimson Bride's exile triggers once though the creature changes control",
        )
        .interaction(&[ACT_OF_AGGRESSION])
        .battlefield(P0, &[OLIVIA])
        .graveyard(P0, &[ELK])
        .battlefield(
            P1,
            &[
                Card::Island,
                Card::Island,
                Card::Plains,
                Card::Island,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P1, &[Prop::Removal, ACT_OF_AGGRESSION, Prop::Regeneration])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(OLIVIA),
            Resolve,
            ME.passes(),
            THEM.casts(Prop::Removal),
            THEM.targets(OLIVIA),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.casts(ACT_OF_AGGRESSION),
            THEM.chooses_number(0),
            Resolve,
            THEM.controls(ELK, 1),
            stack(1),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, ELK, 1),
        ]),
    ];
}
