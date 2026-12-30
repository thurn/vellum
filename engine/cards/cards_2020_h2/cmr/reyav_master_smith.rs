// Generated from the card store by `just card header`: notes go below the end marker.
//! Reyav, Master Smith {R}{W}
//! Legendary Creature — Dwarf Artificer, 2/2
//!
//! Whenever a creature you control that's enchanted or equipped attacks, that creature gains double
//! strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature you control that's enchanted or equipped".
const YOUR_OUTFITTED: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::AnyOf(&[Filter::Enchanted { ours: false }, Filter::Equipped]),
]);

pub static CARD: CardDef = Printed::ReyavMasterSmith
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::A(YOUR_OUTFITTED),
            )
        },
    )
    .effect(&modify(
        Objects::TriggeredOn,
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REYAV: &str = Card::ReyavMasterSmith;
    const SCIMITAR: &str = Prop::Equipment;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An enchanted and equipped creature triggers Reyav once")
                .interaction(&[Card::HolyStrength])
                .hand(P0, &[Card::HolyStrength])
                .battlefield(P0, &[REYAV, BEAR, SCIMITAR, Card::Plains, Card::Plains])
                .actions(&[
                    ME.activates(SCIMITAR, 1),
                    ME.targets(BEAR),
                    Resolve,
                    ME.casts(Card::HolyStrength),
                    ME.targets(BEAR),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BEAR),
                    ME.done_attacking(),
                    stack(1),
                    Resolve,
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(12),
                ]),
        ];
}
