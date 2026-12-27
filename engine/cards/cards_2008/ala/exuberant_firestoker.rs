// Generated from the card store by `just card header`: notes go below the end marker.
//! Exuberant Firestoker {2}{R}
//! Creature — Human Druid Shaman, 1/1
//!
//! At the beginning of your end step, if you control a creature with power 5 or greater, you may
//! have this creature deal 2 damage to target player or planeswalker.
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (unread 8199df1de34b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExuberantFirestoker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(5),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&may(you(), &deal_damage_to_any_target(2))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
