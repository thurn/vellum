// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulking Metamorph {9}
//! Artifact Creature — Shapeshifter, 7/7
//!
//! Prototype {2}{U}{U} — 3/3 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! You may have this creature enter as a copy of an artifact or creature you control, except it's
//! an artifact creature in addition to its other types, and its power and toughness are equal to
//! this creature's power and toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] = &[Ability::replacing(&Replacement::enter_as_copy(
    &Filter::All(&[
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        Filter::Whose(&Players::You),
    ]),
    Some(ExceptIx::new(0)),
))];
const FACE: Face = Printed::HulkingMetamorph
    .abilities(ABILITIES)
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
        (4, Reference::Name),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::AddCardTypes(Types::ARTIFACT.union(Types::CREATURE)),
        CopyChange::SourcePowerToughness,
    ])]);

pub static CARD: CardDef = card(Card::HulkingMetamorph, &[FACE, FACE.prototyped()]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const METAMORPH: &str = Card::HulkingMetamorph;
    /// A token, so that the only card of its name is the copy.
    const TREASURE: &str = "Treasure Token";
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("cast normally, its copy of an artifact is 7/7")
            .interaction(&[Card::CurrencyConverter, TREASURE])
            .permanents(P0, &[Permanent::token(TREASURE)])
            .battlefield(
                P0,
                &[
                    ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ],
            )
            .hand(P0, &[METAMORPH])
            .hand(P1, &[Card::CurrencyConverter])
            .actions(&[
                ME.casts(METAMORPH),
                Resolve,
                ME.picks_up_to(TREASURE),
                ME.pt(TREASURE, 7, 7),
            ]),
        Scenario::new("cast prototyped, its copy of an artifact is 3/3")
            .interaction(&[Card::CurrencyConverter, TREASURE])
            .permanents(P0, &[Permanent::token(TREASURE)])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[METAMORPH])
            .hand(P1, &[Card::CurrencyConverter])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: METAMORPH,
                    face: FaceIx::PROTOTYPE,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.picks_up_to(TREASURE),
                ME.pt(TREASURE, 3, 3),
            ]),
    ];
}
