// Generated from the card store by `just card header`: notes go below the end marker.
//! Efflorescence {2}{G}
//! Instant
//!
//! Put two +1/+1 counters on target creature.
//! Infusion — If you gained life this turn, that creature also gains trample and indestructible
//! until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Efflorescence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            if_then(
                you_gained_life_at_least(1),
                &modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE),
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::last(0, "Infusion")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("after you gain life, the creature also gets trample and indestructible")
                .interaction(&[Card::Revitalize, Card::Murder])
                .battlefield(
                    P0,
                    &[
                        Prop::Vanilla,
                        Card::Plains,
                        Card::Plains,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .battlefield(
                    P1,
                    &[Prop::GreenCreature, Card::Swamp, Card::Swamp, Card::Swamp],
                )
                .hand(P0, &[Card::Revitalize, Card::Efflorescence])
                .hand(P1, &[Card::Murder])
                .actions(&[
                    ME.casts(Card::Revitalize),
                    Resolve,
                    ME.casts(Card::Efflorescence),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.pt(Prop::Vanilla, 4, 3),
                    ME.passes(),
                    THEM.casts(Card::Murder),
                    THEM.targets(Prop::Vanilla),
                    ME.controls(Prop::Vanilla, 1),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(18),
                ]),
        ];
}
