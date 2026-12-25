// Generated from the card store by `just card header`: notes go below the end marker.
//! Baral and Kari Zev {1}{U}{R}
//! Legendary Creature — Human, 2/4
//!
//! First strike, menace
//! Whenever you cast your first instant or sorcery spell each turn, you may cast a spell with
//! lesser mana value that shares a card type with it from your hand without paying its mana cost.
//! If you don't, create First Mate Ragavan, a legendary 2/1 red Monkey Pirate creature token. It
//! gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RAGAVAN: CardDef = Token::FirstMateRagavan.card();

pub static CARD: CardDef = Printed::BaralAndKariZev
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::MENACE))
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, instant_or_sorcery())
            .numbered(CastNumber::ByCasterMatching(1)),
    )
    .effect(&sequence(&[
        Effect::MayCast {
            player: you(),
            card: cards_in(Zone::Hand, &you(), Filter::Any),
            terms: &CastTerms::FREE.spells(&Filter::SharesCardTypeWith(&Objects::TriggeredOn)),
            free_below: Some(Amount::ManaValue(Objects::TriggeredOn)),
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        },
        if_then(
            Condition::Not(&Condition::Did),
            &sequence(&[
                create_tokens(you(), &RAGAVAN, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ]))])
    .card()
    .creating(&[&RAGAVAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PAIR: &str = Card::BaralAndKariZev;
    const LANDS: &[&str] = &[PAIR, Card::Island, Card::Island, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        // Counterspell is an instant of mana value 2, and Oust is a sorcery.
        Scenario::new("the free spell shares a card type and has lesser mana value")
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Prop::Removal, Prop::Instant, Prop::Sorcery])
            .actions(&[
                ME.casts(Prop::Removal),
                Resolve,
                ME.deciding(DecisionKind::CastOffer, 2),
                ME.chooses(DecisionKind::CastOffer, Prop::Instant),
                ME.controls("First Mate Ragavan", 0),
            ]),
        Scenario::new("with no spell to cast First Mate Ragavan arrives with haste")
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Prop::Removal, Prop::Sorcery])
            .actions(&[
                ME.casts(Prop::Removal),
                Resolve,
                ME.controls("First Mate Ragavan", 1),
                ME.has(Zone::Hand, Prop::Sorcery, 1),
            ]),
    ];
}
