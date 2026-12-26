// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Who Shakes the World {3}{G}{G}
//! Legendary Planeswalker — Nissa, loyalty 5
//!
//! Whenever you tap a Forest for mana, add an additional {G}.
//! +1: Put three +1/+1 counters on up to one target noncreature land you control. Untap it. It
//! becomes a 0/0 Elemental creature with vigilance and haste that's still a land.
//! −8: You get an emblem with "Lands you control have indestructible." Search your library for any
//! number of Forest cards, put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static EMBLEM: CardDef = card(
    "Nissa, Who Shakes the World Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])],
);

pub static CARD: CardDef = Printed::NissaWhoShakesTheWorld
    .abilities(&[
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(Filter::Subtype(Subtype::Forest)),
            Added::Of(ManaSet::one(ManaColor::Green)),
        )),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 3),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                        Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::HASTE)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::Indefinite,
                ),
            ])),
        Ability::activated(Cost::loyalty(-8)).effect(&sequence(&[
            get_emblem(you(), &EMBLEM),
            Effect::Search {
                player: Players::You,
                filter: Filter::Subtype(Subtype::Forest),
                count: Amount::Fixed(u8::MAX),
                found: Found::OntoBattlefieldTapped,
            },
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);
