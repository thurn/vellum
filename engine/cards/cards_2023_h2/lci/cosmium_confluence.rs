// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmium Confluence {4}{G}
//! Sorcery
//!
//! Choose three. You may choose the same mode more than once.
//! • Search your library for a Cave card, put it onto the battlefield tapped, then shuffle.
//! • Put three +1/+1 counters on a Cave you control. It becomes a 0/0 Elemental creature with
//! haste. It's still a land.
//! • Destroy target enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAVE_BECOMES_A_CREATURE: Effect = sequence(&[
    choose(
        you(),
        permanents(Filter::All(&[Filter::Subtype(Subtype::Cave), yours()])),
        Prompt::new(Purpose::Choose).most(1),
    ),
    add_counters(those(), CounterKind::PlusOne, 3),
    modify(
        those(),
        &[
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtype(Subtype::Elemental),
            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
            Modification::AddKeywords(Keywords::HASTE),
        ],
        Duration::Indefinite,
    ),
]);

pub static CARD: CardDef = Printed::CosmiumConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(
                    &search(
                        you(),
                        Filter::Subtype(Subtype::Cave),
                        Found::OntoBattlefieldTapped,
                    ),
                    &[],
                ),
                Mode::new(&CAVE_BECOMES_A_CREATURE, &[]),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
                ),
            ],
        )
        .repeating(),
    )])
    .card();
