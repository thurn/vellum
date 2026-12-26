// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Mastery {5}{G}
//! Sorcery
//!
//! You may pay {3}{G} rather than pay this spell's mana cost.
//! Search your library for up to four basic land cards and reveal them. Put one of them onto the
//! battlefield tapped under an opponent's control if the {3}{G} cost was paid. Put two of them onto
//! the battlefield tapped under your control and the rest into your hand. Then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The revealed cards that no instruction has moved out of the library yet.
const FOUND: Objects = Objects::Matching(
    &Objects::RevealedBy(&Players::You),
    Filter::InZone(Zone::Library),
);

const fn onto_battlefield_tapped(under: Option<Players>) -> vellum_card::PutOnto {
    vellum_card::PutOnto {
        objects: Objects::Those,
        under,
        tapped: true,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }
}

/// "Put [count] of them": all of them when fewer are left.
const fn pick(count: u8) -> Effect {
    Effect::ChooseCards {
        player: Players::You,
        among: FOUND,
        count: Amount::Fixed(count),
        limit: PickLimit::Exactly,
        prompt: Prompt::new(Purpose::Choose),
    }
}

pub static CARD: CardDef = Printed::VerdantMastery
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChooseCards {
            player: Players::You,
            among: Objects::InZoneOf {
                zone: Zone::Library,
                players: &Players::You,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
            },
            count: Amount::Fixed(4),
            limit: PickLimit::UpTo,
            prompt: Prompt::new(Purpose::Search),
        },
        reveal(those()),
        if_then(
            Condition::Paid(CastingKind::Alternative),
            &sequence(&[
                choose_value(you(), ChosenKind::Opponent),
                pick(1),
                put_onto_battlefield(&onto_battlefield_tapped(Some(Players::Chosen))),
            ]),
        ),
        pick(2),
        put_onto_battlefield(&onto_battlefield_tapped(None)),
        Effect::ReturnToHand(FOUND),
        shuffle(you()),
    ]))])
    .casting(&[CastingOption::alternative(mana("{3}{G}"), &[])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASTERY: &str = Card::VerdantMastery;
    const LANDS: [&str; 4] = [Card::Island, Card::Swamp, Card::Mountain, Card::Plains];

    /// P0 casts Verdant Mastery for {3}{G}.
    const ALTERNATIVE: Action = Action::Cast {
        player: P0,
        card: MASTERY,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Verdant Mastery's alternative cost gives an opponent one of the lands")
            .battlefield(P0, &[Card::Forest; 4])
            .hand(P0, &[MASTERY])
            .library(P0, &LANDS)
            .actions(&[
                ALTERNATIVE,
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.picks_up_to(Card::Swamp),
                ME.picks_up_to(Card::Mountain),
                ME.picks_up_to(Card::Plains),
                ME.picks(Card::Island),
                ME.picks(Card::Swamp),
                ME.picks(Card::Mountain),
                THEM.controls(Card::Island, 1),
                ME.controls(Card::Swamp, 1),
                ME.controls(Card::Mountain, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        Scenario::new("Verdant Mastery for its mana cost puts two lands onto the battlefield")
            .battlefield(P0, &[Card::Forest; 6])
            .hand(P0, &[MASTERY])
            .library(P0, &LANDS)
            .actions(&[
                ME.casts(MASTERY),
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.picks_up_to(Card::Swamp),
                ME.picks_up_to(Card::Mountain),
                ME.picks_up_to(Card::Plains),
                ME.picks(Card::Island),
                ME.picks(Card::Swamp),
                ME.controls(Card::Island, 1),
                ME.controls(Card::Swamp, 1),
                ME.has(Zone::Hand, Card::Mountain, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
    ];
}
