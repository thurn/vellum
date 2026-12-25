// Generated from the card store by `just card header`: notes go below the end marker.
//! Krenko, Baron of Tin Street {2}{R}
//! Legendary Creature — Goblin, 3/3
//!
//! Haste
//! {T}, Sacrifice an artifact: Put a +1/+1 counter on each Goblin you control.
//! Whenever an artifact is put into a graveyard from the battlefield, you may pay {R}. If you do,
//! create a 1/1 red Goblin creature token. It gains haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static GOBLIN: CardDef = Token::GoblinToken.card();

const ARTIFACT_PUT_INTO_A_GRAVEYARD: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::Types(Types::ARTIFACT)),
);

pub static CARD: CardDef = Printed::KrenkoBaronOfTinStreet
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .effect(&add_counters(
            permanents(Filter::All(&[Filter::Subtype(Subtype::Goblin), yours()])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&ARTIFACT_PUT_INTO_A_GRAVEYARD).effect(&sequence(&[
            may_pay(you(), mana("{R}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_tokens(you(), &GOBLIN, 1),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[&GOBLIN]);
