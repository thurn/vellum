// Generated from the card store by `just card header`: notes go below the end marker.
//! The Legend of Yangchen {3}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Starting with you, each player chooses up to one permanent with mana value 3 or greater from
//! among permanents your opponents control. Exile those permanents.
//! II — You may have target opponent draw three cards. If you do, draw three cards.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Avatar Yangchen
//! Legendary Creature — Avatar, 4/5
//!
//! Flying
//! Whenever you cast your second spell each turn, airbend up to one other target nonland permanent.
//! (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN_AMONG: Objects = cards_in(
    Zone::Battlefield,
    &Players::EachOpponent,
    Filter::Stat {
        stat: Stat::ManaValue,
        cmp: Comparison::AtLeast,
        value: StatValue::Number(3),
    },
);

pub static CARD: CardDef = card_with_shape(
    Card::TheLegendOfYangchen,
    PrintedShape::TheLegendOfYangchen,
    &[
        Printed::TheLegendOfYangchen.abilities(&[
            Ability::chapter(1).effect(&sequence(&[
                starting_with_you(
                    each_player(),
                    &may_choose(
                        that_player(),
                        CHOSEN_AMONG,
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                ),
                exile(those()),
            ])),
            Ability::chapter(2)
                .target(&TargetSpec::opponent())
                .effect(&sequence(&[
                    may(you(), &draw(target_player(), 3)),
                    if_then(if_you_do(), &draw(you(), 3)),
                ])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::AvatarYangchen
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(
                &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
            )
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, nonland()).other())
            .effect(&airbend(target()))]),
    ],
);
