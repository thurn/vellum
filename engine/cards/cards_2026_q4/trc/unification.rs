// Generated from the card store by `just card header`: notes go below the end marker.
//! Unification {3}{W}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — The owner of up to one target creature draws two cards, then shuffles that creature into
//! their library.
//! II — You may put a Spacecraft card from your hand or graveyard onto the battlefield.
//! III — You and target opponent each draw two cards.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPACECRAFT: Filter = Filter::Subtype(Subtype::Spacecraft);

pub static CARD: CardDef = Printed::Unification
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                draw(owner_of(target()), 2),
                shuffle_into(owner_of(target()), target()),
            ])),
        Ability::chapter(2).effect(&sequence(&[
            may_choose_hidden(
                you(),
                Objects::And(
                    &cards_in(Zone::Hand, &Players::You, SPACECRAFT),
                    &cards_in(Zone::Graveyard, &Players::You, SPACECRAFT),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
        ])),
        Ability::chapter(3)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[draw(you(), 2), draw(target_player(), 2)])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGA: &str = Card::Unification;
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The owner draws two and shuffles the creature away, then a Spacecraft returns",
    )
    .hand(P0, &[SAGA])
    .battlefield(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Plains,
            Card::Plains,
            Card::Plains,
        ],
    )
    .battlefield(P1, &[Prop::Vanilla])
    .graveyard(P0, &[Card::TranswarpHub])
    .library(P0, &[Card::Island; 8])
    .library(P1, &[Card::Island; 8])
    .interaction(&[Card::TranswarpHub])
    .actions(&[
        ME.casts(SAGA),
        Resolve,
        ME.target_count(1),
        Resolve,
        THEM.has_cards(Zone::Hand, 2),
        THEM.controls(Prop::Vanilla, 0),
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        ME.picks_up_to(Card::TranswarpHub),
        ME.controls(Card::TranswarpHub, 1),
    ])];
}
