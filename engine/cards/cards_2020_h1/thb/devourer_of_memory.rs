// Generated from the card store by `just card header`: notes go below the end marker.
//! Devourer of Memory {U}{B}
//! Creature — Nightmare, 2/1
//!
//! Whenever one or more cards are put into your graveyard from your library, this creature gets
//! +1/+1 until end of turn and can't be blocked this turn.
//! {1}{U}{B}: Mill a card.
// End of the generated card header.
// Provisional (unread b5ebd4b98fe6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevourerOfMemory
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Library),
                    },
                    vellum_card::Subject::A(Filter::Any),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
        Ability::activated(Cost::mana(mana("{1}{U}{B}"))).effect(&mill(you(), 1)),
    ])
    .card();
