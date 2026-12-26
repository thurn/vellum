// Generated from the card store by `just card header`: notes go below the end marker.
//! Athreos, Shroud-Veiled {4}{W}{B}
//! Legendary Enchantment Creature — God, 4/7
//!
//! Indestructible
//! As long as your devotion to white and black is less than seven, Athreos isn't a creature.
//! At the beginning of your end step, put a coin counter on another target creature.
//! Whenever a creature with a coin counter on it dies or is put into exile, return that card to the
//! battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::AthreosShroudVeiled
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::WHITE.union(Colors::BLACK),
                },
                Comparison::LessThan,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&add_counters(target(), CounterKind::Coin, 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::DiesOrExiled,
            vellum_card::Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                with_counter(CounterKind::Coin),
            ])),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            // The card is in whichever of the two zones it went to, so the other is empty.
            objects: Objects::And(
                &Objects::TriggeredOnIn(Zone::Graveyard),
                &Objects::TriggeredOnIn(Zone::Exile),
            ),
            under: Some(you()),
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
