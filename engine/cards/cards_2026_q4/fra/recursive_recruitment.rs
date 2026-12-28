// Generated from the card store by `just card header`: notes go below the end marker.
//! Recursive Recruitment {2}{U}{B}
//! Sorcery
//!
//! Create two 2/2 colorless Wizard Soldier creature tokens named Cadet. If this spell was cast from
//! a graveyard, put a +1/+1 counter on each of them for every three cards in your graveyard.
//! Flashback {6}{U}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Recursive Recruitment
static CADET: CardDef = Token::Cadet.card();

pub static CARD: CardDef = Printed::RecursiveRecruitment
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &CADET, 2),
        if_then(
            Condition::CastFrom(Objects::This, Zone::Graveyard),
            &Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::DividedBy {
                    of: &Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
                    by: 3,
                },
            },
        ),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{U}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&CADET]);
