// Generated from the card store by `just card header`: notes go below the end marker.
//! Q, Stacking the Deck {2}{R}{R}
//! Legendary Creature — Q, 4/4
//!
//! When Q enters, shuffle your library, then exile cards from the top of your library until you
//! exile a nonland card. That nonland card gains "Exile a card from your hand: Create a copy of
//! this card. You may cast the copy. Activate only during your turn and only if this card is
//! exiled."
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::effect::gain_in_exile;

/// "That nonland card gains ..."
const GAINS: KeywordEffect = gain_in_exile(those(), 0);

pub static CARD: CardDef = Printed::QStackingTheDeck
    .abilities(&[when_enters(&sequence(&[
        shuffle(you()),
        Effect::ExileUntil {
            player: you(),
            matching: ExileMatch::Card {
                filter: nonland(),
                below: None,
            },
            when_found: &Effect::Keyword(&GAINS),
        },
    ]))])
    .grants(&[
        Ability::activated(Cost::part(&CostPart::exile(1, Zone::Hand, Filter::Any)))
            .in_zones(ZoneSet::EXILE)
            .during_your_turn()
            .effect(&may_cast_copy_on(you(), this(), &CastTerms::PLAIN)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::QStackingTheDeck;
    const BEARS: &str = Card::GrizzlyBears;
    const MOUNTAIN: &str = Card::Mountain;
    const FOREST: &str = Card::Forest;

    const BASE: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST, FOREST,
            ],
        )
        .library(P0, &[BEARS; 4])
        .library(P1, &[MOUNTAIN; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("the exiled card is copied for its mana cost and keeps the ability")
            .hand(P0, &[SELF, MOUNTAIN, MOUNTAIN])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, BEARS, 1),
                ME.activates_given(BEARS, 0),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                // The card stays in exile and keeps the ability.
                ME.has(Zone::Exile, BEARS, 1),
                ME.has(Zone::Exile, MOUNTAIN, 1),
                ME.activates_given(BEARS, 0),
                Resolve,
                // One untapped land doesn't pay for a second copy.
                ME.controls(BEARS, 1),
                ME.has(Zone::Exile, MOUNTAIN, 2),
            ]),
        BASE.titled("the exiled card is still copied after leaving exile")
            .interaction(&[Card::PullFromEternity])
            .hand(P0, &[SELF, MOUNTAIN])
            .battlefield(P1, &[Card::Plains])
            .hand(P1, &[Card::PullFromEternity])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, BEARS, 1),
                ME.activates_given(BEARS, 0),
                THEM.casts(Card::PullFromEternity),
                THEM.targets(BEARS),
                // Pull from Eternity resolves, moving Grizzly Bears to the graveyard, and then
                // the activated ability resolves and still offers a copy in exile using last
                // known information.
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Exile, BEARS, 0),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
