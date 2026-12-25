// Generated from the card store by `just card header`: notes go below the end marker.
//! Archangel Elspeth {2}{W}{W}
//! Legendary Planeswalker — Elspeth, loyalty 4
//!
//! +1: Create a 1/1 white Soldier creature token with lifelink.
//! −2: Put two +1/+1 counters on target creature. It becomes an Angel in addition to its other
//! types and gains flying.
//! −6: Return all nonland permanent cards with mana value 3 or less from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Archangel Elspeth
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::ArchangelElspeth
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 2),
                modify(
                    target(),
                    &[
                        Modification::AddSubtype(Subtype::Angel),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::Indefinite,
                ),
            ])),
        Ability::activated(Cost::loyalty(-6)).effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Not(&Filter::Types(Types::LAND)),
                mana_value_at_most(3),
            ]),
        ))),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&SOLDIER]);
