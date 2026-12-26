// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidetsugu, Devouring Chaos {3}{B}
//! Legendary Creature — Ogre Demon, 4/4
//!
//! {B}, Sacrifice a creature: Scry 2.
//! {2}{R}, {T}: Exile the top card of your library. You may play that card this turn. When you
//! exile a nonland card this way, Hidetsugu deals damage equal to the exiled card's mana value to
//! any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HidetsuguDevouringChaos
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .effect(&scry(you(), 2)),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP])).effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
            reflexive_carrying_objects(Condition::Is(those(), nonland()), 2, &Objects::Those),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaValue(Objects::Carried),
            }),
    ])
    .card();
