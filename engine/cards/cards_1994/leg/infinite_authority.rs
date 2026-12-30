// Generated from the card store by `just card header`: notes go below the end marker.
//! Infinite Authority {W}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature blocks or becomes blocked by a creature with toughness 3 or less,
//! destroy the other creature at end of combat. At the beginning of the next end step, if that
//! creature was destroyed this way, put a +1/+1 counter on the first creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLOCK: Trigger = Trigger::of(
    TriggerEvent::BlocksOrBecomesBlocked {
        by: Some(&Filter::All(&[creature(), toughness_at_most(3)])),
    },
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::InfiniteAuthority
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&BLOCK).effect(&delay_with(
            2,
            Objects::And(&Objects::Carried, &Objects::TriggeredOn),
        )),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sequence(&[
                destroy(other_carried()),
                if_then(
                    Condition::Compare(
                        Amount::DestroyedThisWay,
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &delay_with(3, first_carried()),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&add_counters(Objects::Carried, CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUTHORITY: &str = Card::InfiniteAuthority;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The creature it blocked is destroyed, and then the enchanted one grows")
                .interaction(&[Card::WallOfStone])
                .battlefield(
                    P0,
                    &[Card::WallOfStone, Card::Plains, Card::Plains, Card::Plains],
                )
                .battlefield(P1, &[Prop::GreenCreature])
                .hand(P0, &[AUTHORITY])
                .actions(&[
                    ME.casts(AUTHORITY),
                    ME.targets(Card::WallOfStone),
                    Resolve,
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.attacks_with(Prop::GreenCreature),
                    ME.chooses(DecisionKind::Blocker, Card::WallOfStone),
                    Resolve,
                    advance_to(2, TurnStep::PostcombatMain),
                    THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                    ME.pt(Card::WallOfStone, 0, 8),
                    advance_to(3, TurnStep::Upkeep),
                    ME.pt(Card::WallOfStone, 1, 9),
                ]),
        ];
}
