// Generated from the card store by `just card header`: notes go below the end marker.
//! Kelsien, the Plague {R}{W}{B}
//! Legendary Creature — Human Assassin, 2/2
//!
//! Vigilance, haste
//! Kelsien gets +1/+1 for each experience counter you have.
//! {T}: Kelsien deals 1 damage to target creature you don't control. When that creature dies this
//! turn, you get an experience counter.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KelsienThePlague
    .keywords(Keywords::HASTE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::PlayerCounters(Players::You, CounterKind::Experience),
                &Amount::PlayerCounters(Players::You, CounterKind::Experience),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
                delay_with(2, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
