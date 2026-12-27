// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon, Champion of Justice {2}{W}{W}
//! Legendary Planeswalker — Gideon, loyalty 4
//!
//! +1: Put a loyalty counter on Gideon for each creature target opponent controls.
//! 0: Until end of turn, Gideon becomes a Human Soldier creature with power and toughness each
//! equal to the number of loyalty counters on him and gains indestructible. He's still a
//! planeswalker. Prevent all damage that would be dealt to him this turn.
//! −15: Exile all other permanents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LOYALTY: Amount = Amount::Counters(Objects::This, CounterKind::Loyalty);

pub static CARD: CardDef = Printed::GideonChampionOfJustice
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::opponent())
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Loyalty,
                count: Amount::Count(&permanents_controlled_by(
                    &target_player(),
                    Filter::Types(Types::CREATURE),
                )),
            }),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetBasePt(&LOYALTY, &LOYALTY),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Human),
                    Modification::AddSubtype(Subtype::Soldier),
                ],
                Duration::EndOfTurn,
            ),
            prevent_damage(
                Recipients::Permanents(this()),
                Prevention::All,
                None,
                PreventSide::To,
                false,
            ),
        ])),
        Ability::activated(Cost::loyalty(-15))
            .effect(&exile(Objects::Other(&permanents(Filter::Any)))),
    ])
    .card();
