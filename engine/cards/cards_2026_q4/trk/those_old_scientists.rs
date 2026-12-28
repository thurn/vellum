// Generated from the card store by `just card header`: notes go below the end marker.
//! Those Old Scientists {2}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw
//! step, add a lore counter. Sacrifice after III.)
//! I — Draw two cards, then discard two cards.
//! II — Return up to one target artifact, instant, or sorcery card from your graveyard to your
//! hand.
//! III — Choose up to two target cards in graveyards. The owners of those cards shuffle them into
//! their libraries.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoseOldScientists
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[draw(you(), 2), discard(you(), 2)])),
        Ability::chapter(2)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::chapter(3)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&shuffle_into(Players::OwnerOf(target()), target())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Those Old Scientists shuffles cards from both graveyards away")
                .permanents(
                    P0,
                    &[Permanent::new(Card::ThoseOldScientists).counters(CounterKind::Lore, 2)],
                )
                .graveyard(P0, &[Prop::Vanilla])
                .graveyard(P1, &[Prop::Artifact])
                .library(P0, &[Card::Island, Card::Island, Card::Island])
                .library(P1, &[Card::Island, Card::Island, Card::Island])
                .actions(&[
                    advance_to(3, TurnStep::Draw),
                    ME.passes(),
                    ME.target_count(2),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    THEM.has(Zone::Graveyard, Prop::Artifact, 0),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 0),
                ]),
        ];
}
