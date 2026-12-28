// Generated from the card store by `just card header`: notes go below the end marker.
//! Journey of Discovery {2}{G}
//! Sorcery
//!
//! Choose one —
//! • Search your library for up to two basic land cards, reveal them, put them into your hand, then
//! shuffle.
//! • You may play up to two additional lands this turn.
//! Entwine {2}{G} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JourneyOfDiscovery
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Search {
                player: you(),
                filter: Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
                count: Amount::Fixed(2),
                found: Found::RevealToHand,
            },
            &[],
        ),
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::ExtraLandPlays(2),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}{G}"),
        parts: &[],
    }])
    .card();
