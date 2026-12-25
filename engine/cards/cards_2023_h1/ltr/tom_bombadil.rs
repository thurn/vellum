// Generated from the card store by `just card header`: notes go below the end marker.
//! Tom Bombadil {W}{U}{B}{R}{G}
//! Legendary Creature — God Bard, 4/4
//!
//! As long as there are four or more lore counters among Sagas you control, Tom Bombadil has
//! hexproof and indestructible.
//! Whenever the final chapter ability of a Saga you control resolves, reveal cards from the top of
//! your library until you reveal a Saga card. Put that card onto the battlefield and the rest on
//! the bottom of your library in a random order. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAGAS_YOU_CONTROL: Filter = Filter::All(&[Filter::Subtype(Subtype::Saga), yours()]);
const FINAL_CHAPTER: Trigger = Trigger::final_saga_chapter_resolves(Players::You);

pub static CARD: CardDef = Printed::TomBombadil
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: SAGAS_YOU_CONTROL,
                    },
                    CounterKind::Lore,
                ),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
        }),
        Ability::triggered(&FINAL_CHAPTER)
            .triggers_once_each_turn()
            .effect(&reveal_until_then(
                you(),
                Filter::Subtype(Subtype::Saga),
                &Revealed {
                    found: PutTo::Battlefield { tapped: false },
                    rest: LibraryRest::Bottom(LibraryOrder::Random),
                    matches: 1,
                },
            )),
    ])
    .card();
