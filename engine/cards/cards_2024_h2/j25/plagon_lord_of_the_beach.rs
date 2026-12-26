// Generated from the card store by `just card header`: notes go below the end marker.
//! Plagon, Lord of the Beach {2}{U}
//! Legendary Creature — Starfish Wizard, 0/3
//!
//! When Plagon enters, draw a card for each creature you control with toughness greater than its
//! power.
//! {W/U}: Target creature you control assigns combat damage equal to its toughness rather than its
//! power this turn.
// End of the generated card header.
// Provisional (unread 2a318dcd0640, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagonLordOfTheBeach
    .abilities(&[
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Stat {
                    stat: Stat::Toughness,
                    cmp: Comparison::MoreThan,
                    value: StatValue::OwnPower,
                },
            ]))),
        }),
        Ability::activated(Cost::mana(mana("{W/U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&change_rule(
                &assigns_combat_damage(target(), Assigns::Toughness),
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
