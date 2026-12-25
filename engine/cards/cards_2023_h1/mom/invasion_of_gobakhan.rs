// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Gobakhan {1}{W}
//! Battle — Siege, defense 3
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, look at target opponent's hand. You may exile a nonland card from it.
//! For as long as that card remains exiled, its owner may play it. A spell cast this way costs {2}
//! more to cast.
//!
//! Lightshield Array
//! Enchantment
//!
//! At the beginning of your end step, put a +1/+1 counter on each creature that attacked this turn.
//! Sacrifice this enchantment: Creatures you control gain hexproof and indestructible until end of
//! turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfGobakhan,
    PrintedShape::InvasionOfGobakhan,
    &[
        Printed::InvasionOfGobakhan.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::opponent())
                .effect(&sequence(&[
                    look_at(you(), hand_of(&target_player())),
                    may_choose(
                        you(),
                        cards_in(Zone::Hand, &target_player(), nonland()),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Exile, Place::None),
                    ),
                    exile(those()),
                    permit_cast(
                        owner_of(those()),
                        those(),
                        Duration::Indefinite,
                        CastTerms::PLAIN.costing_more(2).played(),
                    ),
                ])),
        ]),
        Printed::LightshieldArray.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AttackedThisTurn,
                ])),
                CounterKind::PlusOne,
                1,
            )),
            Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
                permanents(creature_you_control()),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            )),
        ]),
    ],
);
