// Generated from the card store by `just card header`: notes go below the end marker.
//! Inscription of Insight {3}{U}
//! Sorcery
//!
//! Kicker {2}{U}{U}
//! Choose one. If this spell was kicked, choose any number instead.
//! • Return up to two target creatures to their owners' hands.
//! • Scry 2, then draw two cards.
//! • Target player creates an X/X blue Illusion creature token, where X is the number of cards in
//! their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

static ILLUSION: CardDef = Token::IllusionToken
    .abilities(&[Ability::sized_by_x()])
    .card();

/// "Target player creates an X/X blue Illusion creature token, where X is the number of cards in
/// their hand."
static SIZED_ILLUSION: SizedTokens = SizedTokens {
    player: target_player(),
    token: &ILLUSION,
    count: Amount::Fixed(1),
    size: Amount::Count(&cards_in(Zone::Hand, &target_player(), Filter::Any)),
};

pub static CARD: CardDef = Printed::InscriptionOfInsight
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{U}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[Ability::modal(&Modal::any_if_kicked(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        ),
        Mode::new(&sequence(&[scry(you(), 2), draw(you(), 2)]), &[]),
        Mode::new(
            &Effect::CreateSizedTokens(&SIZED_ILLUSION),
            &[TargetSpec::player()],
        ),
    ]))])
    .card()
    .creating(&[&ILLUSION]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::InscriptionOfInsight;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    const DONE: Action = ME.answers(DecisionKind::Mode, Pick::Pass);

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }
    const BEARS: &str = Card::GrizzlyBears;
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[SPELL])
        .battlefield(P0, &[Card::Island; 8])
        .library(P0, &[Card::Forest, Card::Swamp, Card::Plains])
        .hand(P1, &[Card::Forest; 3])
        .battlefield(P1, &[BEARS]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("kicked, the token counts its controller's hand")
            .actions(&[
                KICKED,
                mode(0),
                mode(2),
                DONE,
                ME.target_count(1),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Hand, BEARS, 1),
                THEM.token_pt("Illusion Token", 4, 4),
            ]),
        BASE.titled("kicked, no mode may be chosen")
            .actions(&[
                KICKED,
                DONE,
                Resolve,
                ME.has(Zone::Graveyard, SPELL, 1),
                THEM.controls(BEARS, 1),
            ]),
    ];
}
