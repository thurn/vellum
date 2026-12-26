// Generated from the card store by `just card header`: notes go below the end marker.
//! Baneblade Scoundrel {3}{B}
//! Creature — Human Rogue Werewolf, 4/3
//!
//! Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Baneclaw Marauder
//! Creature — Werewolf, 5/4
//!
//! Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn.
//! Whenever a creature blocking this creature dies, that creature's controller loses 1 life.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread cc1f00871ee3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::InCombatWith(CombatSide::Blocking, &this()),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::BanebladeScoundrel,
    PrintedShape::BanebladeScoundrel,
    &[
        Printed::BanebladeScoundrel
            .abilities(&[
                Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Blocking, &this()),
                    ])),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                )),
                Ability::daybound(),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
        Printed::BaneclawMarauder
            .abilities(&[
                Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Blocking, &this()),
                    ])),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                )),
                Ability::triggered(&TRIGGER_0).effect(&lose_life(controller_of(that_card()), 1)),
                Ability::nightbound(),
            ])
            .wordings(&[
                Wording::of(0).refers(&[(1, Reference::It)]),
                Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))]),
            ]),
    ],
);
