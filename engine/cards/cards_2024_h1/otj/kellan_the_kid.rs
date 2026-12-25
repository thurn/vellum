// Generated from the card store by `just card header`: notes go below the end marker.
//! Kellan, the Kid {G}{W}{U}
//! Legendary Creature — Human Faerie Rogue, 3/3
//!
//! Flying, lifelink
//! Whenever you cast a spell from anywhere other than your hand, you may cast a permanent spell
//! with equal or lesser mana value from your hand without paying its mana cost. If you don't, you
//! may put a land card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KellanTheKid
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::casts_outside_hand(Players::You, Filter::Any)).effect(
            &sequence(&[
                Effect::MayCast {
                    player: you(),
                    card: cards_in(Zone::Hand, &you(), Filter::Any),
                    terms: &CastTerms::FREE.spells(&Filter::Types(Types::PERMANENT)),
                    // Below one more than its mana value: equal or lesser.
                    free_below: Some(Amount::Plus(1, &Amount::ManaValue(Objects::TriggeredOn))),
                    copy: false,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: false,
                    instead: None,
                },
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[
                        may_choose_hidden(
                            you(),
                            cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                            Prompt::new(Purpose::Look)
                                .most(1)
                                .places(Place::Battlefield, Place::None),
                        ),
                        put_onto_battlefield(&PutOnto {
                            objects: those(),
                            under: None,
                            tapped: false,
                            linked: false,
                            attacking: None,
                            counters: &[],
                            changed: &[],
                            attacking_if: None,
                        }),
                    ]),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KELLAN: &str = Card::KellanTheKid;
    const GIANT: &str = Card::BonecrusherGiant;
    const ANALYSIS: &str = Card::DeepAnalysis;

    /// Deep Analysis cast for its flashback is a spell of mana value 4 from outside the hand. Of
    /// Bonecrusher Giant's two faces only the creature is a permanent spell, so the offer is to
    /// decline or to cast that: Stomp, an instant, is not in it.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a permanent card's instant face is not offered as a permanent spell",
    )
    .interaction(&[GIANT, ANALYSIS])
    .battlefield(P0, &[KELLAN, Card::Island, Card::Island])
    .hand(P0, &[GIANT])
    .graveyard(P0, &[ANALYSIS])
    .actions(&[
        Action::Cast {
            player: P0,
            card: ANALYSIS,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        ME.targets_player(ME),
        Resolve,
        ME.deciding(DecisionKind::CastOffer, 2),
        ME.answers(
            DecisionKind::CastOffer,
            Pick::Cast {
                card: GIANT,
                face: FaceIx::FRONT,
                costs: Castings::NONE,
            },
        ),
        Resolve,
        ME.controls(GIANT, 1),
    ])];
}
