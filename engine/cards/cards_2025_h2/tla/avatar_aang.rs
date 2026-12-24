// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar Aang {R}{G}{W}{U}
//! Legendary Creature — Human Avatar Ally, 4/4
//!
//! Flying, firebending 2
//! Whenever you waterbend, earthbend, firebend, or airbend, draw a card. Then if you've done all
//! four this turn, transform Avatar Aang.
//!
//! Aang, Master of Elements
//! Legendary Creature — Avatar Ally, 6/6
//!
//! Flying
//! Spells you cast cost {W}{U}{B}{R}{G} less to cast. (This can reduce generic costs.)
//! At the beginning of each upkeep, you may transform Aang, Master of Elements. If you do, you gain
//! 4 life, draw four cards, put four +1/+1 counters on him, and he deals 4 damage to each opponent.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AvatarAang,
    PrintedShape::AvatarAang,
    &[
        Printed::AvatarAang.keywords(Keywords::FLYING).abilities(&[
            firebending(2),
            Ability::triggered(&Trigger::player_acts(Players::You, Acts::BENDS)).effect(&sequence(
                &[
                    draw(you(), 1),
                    if_then(Condition::BentAll(you()), &transform(this())),
                ],
            )),
        ]),
        Printed::AangMasterOfElements
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::rule_change(&RuleChange::spell_costs(
                    Players::You,
                    Filter::Any,
                    SpellCost::LessMana(&mana("{W}{U}{B}{R}{G}")),
                )),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
                    &sequence(&[
                        may(you(), &transform(this())),
                        if_then(
                            if_you_do(),
                            &sequence(&[
                                gain_life(you(), 4),
                                draw(you(), 4),
                                add_counters(this(), CounterKind::PlusOne, 4),
                                deal_damage_to(Players::EachOpponent, 4),
                            ]),
                        ),
                    ]),
                ),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Avatar Aang sees the earthbend that animates a land")
                .interaction(&[Card::BadgermoleCub])
                .battlefield(P0, &[Card::AvatarAang, Card::Forest, Card::Forest])
                .hand(P0, &[Card::BadgermoleCub])
                .library(P0, &[Card::Island; 2])
                .actions(&[
                    ME.casts(Card::BadgermoleCub),
                    Resolve,
                    Resolve,
                    ME.creature(Card::Forest, true),
                    Resolve,
                    ME.has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
