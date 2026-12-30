// Generated from the card store by `just card header`: notes go below the end marker.
//! Wurmquake {4}{G}{G}
//! Sorcery
//!
//! Corrupted — Create an X/X green Phyrexian Wurm creature token with trample and toxic 1, where X
//! is the amount of mana spent to cast this spell. Then for each opponent with three or more poison
//! counters, you create another one of those tokens.
//! Flashback {8}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SizedTokens;

static PHYREXIAN_WURM: CardDef = Token::PhyrexianWurmToken
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::toxic(1), Ability::sized_by_x()])
    .card();
static FIRST_WURM: SizedTokens = SizedTokens {
    player: you(),
    token: &PHYREXIAN_WURM,
    count: Amount::Fixed(1),
    size: Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
};
static MORE_WURMS: SizedTokens = SizedTokens {
    count: Amount::PlayersWho(
        Players::EachOpponent,
        &Condition::Compare(
            Amount::PlayerCounters(Players::You, CounterKind::Poison),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ),
    ),
    ..FIRST_WURM
};

pub static CARD: CardDef = Printed::Wurmquake
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::CreateSizedTokens(&FIRST_WURM),
        Effect::CreateSizedTokens(&MORE_WURMS),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{8}{G}{G}"),
        parts: &[],
    }])
    .flavor_words(&[FlavorWord::new(0, "Corrupted")])
    .card()
    .creating(&[&PHYREXIAN_WURM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WURMQUAKE: &str = Card::Wurmquake;
    const WURM: &str = "Phyrexian Wurm Token";

    const fn poison(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Poison,
            count,
        }
    }

    const fn casts_for(costs: Castings) -> Action {
        Action::Cast {
            player: P0,
            card: WURMQUAKE,
            face: FaceIx::FRONT,
            costs,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Wurmquake creates another Wurm for each opponent with three poison")
            .seats(3)
            .player_counters(P1, &[poison(3)])
            .player_counters(P2, &[poison(3)])
            .hand(P0, &[WURMQUAKE])
            .battlefield(P0, &[Card::Forest; 6])
            .actions(&[
                ME.casts(WURMQUAKE),
                Resolve,
                ME.controls(WURM, 3),
                ME.token_pt(WURM, 6, 6),
            ]),
        Scenario::new("Wurmquake cast with flashback creates 10/10 Wurms")
            .seats(3)
            .player_counters(P1, &[poison(2)])
            .player_counters(P2, &[poison(3)])
            .graveyard(P0, &[WURMQUAKE])
            .battlefield(P0, &[Card::Forest; 10])
            .actions(&[
                casts_for(Castings::only(0)),
                Resolve,
                ME.controls(WURM, 2),
                ME.token_pt(WURM, 10, 10),
                ME.has(Zone::Exile, WURMQUAKE, 1),
            ]),
        // No mana was spent, so each Wurm is 0/0.
        Scenario::new("Wurmquake cast without paying creates Wurms that die at once")
            .interaction(&[Card::Omniscience])
            .player_counters(P1, &[poison(3)])
            .hand(P0, &[WURMQUAKE])
            .battlefield(P0, &[Card::Omniscience])
            .actions(&[casts_for(Castings::FREE), Resolve, ME.controls(WURM, 0)]),
    ];
}
