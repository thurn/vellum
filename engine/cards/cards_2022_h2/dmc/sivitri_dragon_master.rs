// Generated from the card store by `just card header`: notes go below the end marker.
//! Sivitri, Dragon Master {2}{U}{B}
//! Legendary Planeswalker — Sivitri, loyalty 4
//!
//! +1: Until your next turn, creatures can't attack you or planeswalkers you control unless their
//! controller pays 2 life for each of those creatures.
//! −3: Search your library for a Dragon card, reveal it, put it into your hand, then shuffle.
//! −7: Destroy all non-Dragon creatures.
//! Sivitri, Dragon Master can be your commander.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures can't attack you or planeswalkers you control unless their controller pays 2 life for
/// each of those creatures."
static LIFE_TO_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackLifeCost {
        defended: permanents(Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::You),
        ])),
        life: 2,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::SivitriDragonMaster
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .effect(&change_rule(&LIFE_TO_ATTACK, Duration::UntilYourNextTurn)),
        Ability::activated(Cost::loyalty(-3)).effect(&search(
            you(),
            Filter::Subtype(Subtype::Dragon),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::loyalty(-7)).effect(&destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Dragon)),
        ])))),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
