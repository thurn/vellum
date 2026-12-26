// Generated from the card store by `just card header`: notes go below the end marker.
//! Stensia Uprising {2}{R}{R}
//! Enchantment
//!
//! At the beginning of your end step, create a 1/1 red Human creature token. Then if you control
//! exactly thirteen permanents, you may sacrifice this enchantment. When you do, it deals 7 damage
//! to any target.
// End of the generated card header.
// Provisional (unread a5e7b85676ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stensia Uprising
static HUMAN: CardDef = Token::HumanTokenR.card();

pub static CARD: CardDef = Printed::StensiaUprising
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            create_tokens(you(), &HUMAN, 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::Equal,
                    Amount::Fixed(13),
                ),
                &may(you(), &sacrifice(this())),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(7)),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::StopThen, Join::Stop])
            .refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::StopThen, Join::Stop]),
    ])
    .card()
    .creating(&[&HUMAN]);
