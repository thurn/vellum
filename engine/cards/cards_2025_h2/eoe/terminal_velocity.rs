// Generated from the card store by `just card header`: notes go below the end marker.
//! Terminal Velocity {4}{R}{R}
//! Sorcery
//!
//! You may put an artifact or creature card from your hand onto the battlefield. That permanent
//! gains haste, "When this permanent leaves the battlefield, it deals damage equal to its mana
//! value to each creature," and "At the beginning of your end step, sacrifice this permanent."
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerminalVelocity
    .abilities(&[Ability::spell().effect(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(
                Zone::Hand,
                &you(),
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            ),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
        modify(
            those(),
            &[
                Modification::AddKeywords(Keywords::HASTE),
                Modification::grant(0),
                Modification::grant(1),
            ],
            Duration::Indefinite,
        ),
    ]))])
    .grants(&[
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(creature())),
            amount: Amount::ManaValue(this()),
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sacrifice(this())),
    ])
    .card();
