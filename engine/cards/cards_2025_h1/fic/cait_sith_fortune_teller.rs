// Generated from the card store by `just card header`: notes go below the end marker.
//! Cait Sith, Fortune Teller {3}{R}
//! Legendary Artifact Creature — Cat Moogle, 3/3
//!
//! Lucky Slots — At the beginning of combat on your turn, scry 1, then exile the top card of your
//! library. You may play that card this turn. When you exile a card this way, target creature you
//! control gets +X/+0 until end of turn, where X is that card's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaitSithFortuneTeller
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                scry(you(), 1),
                exile(top_of_library(&Players::You, 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
                reflexive_carrying(Condition::Did, 1, &Amount::ManaValue(Objects::Those)),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Carried,
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Lucky Slots")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
