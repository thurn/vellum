// Generated from the card store by `just card header`: notes go below the end marker.
//! Hiveheart Shaman {3}{G}
//! Creature — Human Shaman, 3/5
//!
//! Whenever this creature attacks, you may search your library for a basic land card that doesn't
//! share a land type with a land you control, put that card onto the battlefield, then shuffle.
//! {5}{G}: Create a 1/1 green Insect creature token. Put X +1/+1 counters on it, where X is the
//! number of basic land types among lands you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Hiveheart Shaman
static INSECT: CardDef = Token::InsectTokenG11.card();

const YOUR_LANDS: Filter = Filter::All(&[land(), yours()]);

/// "A basic land card that doesn't share a land type with a land you control".
const NEW_BASIC: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    land(),
    Filter::Not(&Filter::SharesLandTypeWith(&YOUR_LANDS)),
]);

pub static CARD: CardDef = Printed::HiveheartShaman
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&may(
            you(),
            &search(you(), NEW_BASIC, Found::ThatCardOntoBattlefield),
        )),
        Ability::activated(Cost::mana(mana("{5}{G}")))
            .as_a_sorcery()
            .where_x()
            .effect(&sequence(&[
                create_tokens(you(), &INSECT, 1),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Distinct(Quality::BasicLandType, &permanents(YOUR_LANDS)),
                },
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&INSECT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
