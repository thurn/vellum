// Generated from the card store by `just card header`: notes go below the end marker.
//! Arterial Alchemy {2}{R}
//! Enchantment
//!
//! When this enchantment enters, create a Blood token for each opponent you have. (It's an artifact
//! with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! Blood tokens you control are Equipment in addition to their other types and have "Equipped
//! creature gets +2/+0" and equip {2}.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

static BOOST: Ability = Ability::static_ability(&LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[Modification::ModifyPt(2, 0)],
});

pub static CARD: CardDef = Printed::ArterialAlchemy
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &BLOOD,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Token,
                Filter::Subtype(Subtype::Blood),
            ])),
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Equipment),
                Modification::grant(0),
                Modification::grant(1),
            ],
        }),
    ])
    .grants(&[BOOST, Ability::equip(mana("{2}"))])
    .card()
    .creating(&[&BLOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::BLOOD_TOKEN;

    const ALCHEMY: &str = Card::ArterialAlchemy;

    const CAST: Scenario = Scenario::setup().hand(P0, &[ALCHEMY]).battlefield(
        P0,
        &[
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Prop::Vanilla,
        ],
    );

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("three players give two Blood tokens, one for each opponent")
            .seats(3)
            .actions(&[
                ME.casts(ALCHEMY),
                Resolve,
                Resolve,
                ME.controls(BLOOD_TOKEN, 2),
                ME.has_subtype(BLOOD_TOKEN, Subtype::Equipment, true),
            ]),
        CAST.titled("a Blood stops being Equipment and falls off when the Alchemy leaves")
            .interaction(&[Card::Disenchant])
            .battlefield(P1, &[Card::Plains; 2])
            .hand(P1, &[Card::Disenchant])
            .actions(&[
                ME.casts(ALCHEMY),
                Resolve,
                Resolve,
                ME.controls(BLOOD_TOKEN, 1),
                ME.activates_granted(BLOOD_TOKEN, 1),
                Resolve,
                ME.pt(Prop::Vanilla, 4, 1),
                ME.passes(),
                THEM.casts(Card::Disenchant),
                THEM.targets(ALCHEMY),
                ME.pt(Prop::Vanilla, 2, 1),
                ME.controls(BLOOD_TOKEN, 1),
            ]),
        CAST.titled("a Blood that is Equipment still pays {1} and a discard to draw")
            .hand(P0, &[ALCHEMY, Card::Island, Card::Plains])
            .library(P0, &[Card::Swamp])
            .actions(&[
                ME.casts(ALCHEMY),
                Resolve,
                Resolve,
                ME.activates(BLOOD_TOKEN, 0),
                ME.picks(Card::Island),
                Resolve,
                ME.controls(BLOOD_TOKEN, 0),
                ME.has(Zone::Graveyard, Card::Island, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Hand, Card::Swamp, 1),
            ]),
        CAST.titled("two Alchemies give each Blood +4/+0 for one equip of {2}")
            .hand(P0, &[ALCHEMY, ALCHEMY])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Prop::Vanilla,
                ],
            )
            .actions(&[
                ME.casts(ALCHEMY),
                Resolve,
                Resolve,
                ME.casts(ALCHEMY),
                Resolve,
                Resolve,
                ME.controls(BLOOD_TOKEN, 2),
                ME.activates_granted(BLOOD_TOKEN, 1),
                Resolve,
                ME.pt(Prop::Vanilla, 6, 1),
                ME.tapped(Card::Mountain, 8),
            ]),
    ];
}
