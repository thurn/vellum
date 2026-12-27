// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Nocturnus {1}{B}{B}{B}
//! Creature — Vampire, 3/3
//!
//! Play with the top card of your library revealed.
//! As long as the top card of your library is black, this creature and other Vampire creatures you
//! control get +2/+1 and have flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Black", of the top card of your library.
const TOP_CARD_IS_BLACK: Condition = Condition::CardIs(
    Objects::LibraryTop {
        players: &Players::You,
        count: &Amount::Fixed(1),
    },
    Filter::Colors(Colors::BLACK),
);

pub static CARD: CardDef = Printed::VampireNocturnus
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            // This creature gets the bonus even while it is no Vampire, as a ruling says.
            affected: permanents(Filter::AnyOf(&[
                Filter::OneOf(&Objects::This),
                Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Types(Types::CREATURE),
                    yours(),
                ]),
            ])),
            condition: Some(TOP_CARD_IS_BLACK),
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
