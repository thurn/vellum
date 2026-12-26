// Generated from the card store by `just card header`: notes go below the end marker.
//! Nicol Bolas, God-Pharaoh {4}{U}{B}{R}
//! Legendary Planeswalker — Bolas, loyalty 7
//!
//! +2: Target opponent exiles cards from the top of their library until they exile a nonland card.
//! Until end of turn, you may cast that card without paying its mana cost.
//! +1: Each opponent exiles two cards from their hand.
//! −4: Nicol Bolas deals 7 damage to target opponent, creature an opponent controls, or
//! planeswalker an opponent controls.
//! −12: Exile each nonland permanent your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const THEIRS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::NicolBolasGodPharaoh
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::opponent())
            .effect(&Effect::ExileUntil {
                player: target_player(),
                matching: ExileMatch::Card {
                    filter: Filter::Not(&Filter::Types(Types::LAND)),
                    below: None,
                },
                when_found: &permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.free(),
                ),
            }),
        Ability::activated(Cost::loyalty(1)).effect(&for_each_player(
            Players::EachOpponent,
            &sequence(&[
                choose_cards_among(that_player(), hand_of(&that_player()), 2),
                exile(those()),
            ]),
        )),
        Ability::activated(Cost::loyalty(-4))
            .target(&TargetSpec::one(TargetKind::PermanentOrOpponent, THEIRS))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Fixed(7),
            }),
        Ability::activated(Cost::loyalty(-12)).effect(&exile(permanents(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::Whose(&Players::EachOpponent),
        ])))),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
