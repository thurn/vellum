// Generated from the card store by `just card header`: notes go below the end marker.
//! Sawblade Skinripper {1}{B}{R}
//! Creature — Human Assassin, 3/2
//!
//! Menace
//! {2}, Sacrifice another creature or enchantment: Put a +1/+1 counter on this creature.
//! At the beginning of your end step, if you sacrificed one or more permanents this turn, this
//! creature deals that much damage to any target.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const PERMANENTS_YOU_SACRIFICED: Amount =
    Amount::Tally(Players::You, Tally::PermanentsSacrificed, Span::ThisTurn);

const YOU_SACRIFICED: Condition = Condition::Compare(
    PERMANENTS_YOU_SACRIFICED,
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::SawbladeSkinripper
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&YOU_SACRIFICED)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: PERMANENTS_YOU_SACRIFICED,
            }),
    ])
    .card();
