// Generated from the card store by `just card header`: notes go below the end marker.
//! Eirdu, Carrier of Dawn {3}{W}{W}
//! Legendary Creature — Elemental God, 5/5
//!
//! Flying, lifelink
//! Creature spells you cast have convoke. (Your creatures can help cast those spells. Each creature
//! you tap while casting a creature spell pays for {1} or one mana of that creature's color.)
//! At the beginning of your first main phase, you may pay {B}. If you do, transform Eirdu.
//!
//! Isilu, Carrier of Twilight
//! Legendary Creature — Elemental God, 5/5
//!
//! Flying, lifelink
//! Each other nontoken creature you control has persist. (When it dies, if it had no -1/-1 counters
//! on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
//! At the beginning of your first main phase, you may pay {W}. If you do, transform Isilu.
// End of the generated card header.
// Provisional (unread 0ac0399e9aeb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    card_with_shape(
        Card::EirduCarrierOfDawn,
        PrintedShape::EirduCarrierOfDawn,
        &[
            Printed::EirduCarrierOfDawn
                .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
                .abilities(&[
                    Ability::rule_change(&RuleChange {
                        players: Players::You,
                        what: Governed::GrantPayment {
                            spells: Filter::Types(Types::CREATURE),
                            keyword: Keywords::CONVOKE,
                        },
                        when: When::AsUsual,
                    }),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{B}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ]),
            Printed::IsiluCarrierOfTwilight
                .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
                .abilities(&[
                    Ability::static_ability(&LayerSpec {
                        affected: Objects::Other(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Token),
                            Filter::Whose(&Players::You),
                        ]))),
                        condition: None,
                        modifications: &[Modification::grant(0)],
                    }),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{W}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ])
                .grants(&[Ability::persist()]),
        ],
    );
