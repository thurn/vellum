// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Flame's Catalyst {4}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 5
//!
//! +1: Chandra deals 3 damage to each opponent.
//! −2: You may cast target red instant or sorcery card from your graveyard. If that spell would be
//! put into your graveyard, exile it instead.
//! −8: Discard your hand, then draw seven cards. Until end of turn, you may cast spells from your
//! hand without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static FREE_SPELLS: RuleChange =
    RuleChange::cast_without_paying(Players::You, Filter::Any, Some(Zone::Hand));

pub static CARD: CardDef = Printed::ChandraFlamesCatalyst
    .abilities(&[
        Ability::loyalty(1).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(3),
        }),
        Ability::loyalty(-2)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Colors(Colors::RED),
                instant_or_sorcery(),
                yours(),
            ])))
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::PLAIN.exiled_instead() },
            )),
        Ability::loyalty(-8).effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            draw(you(), 7),
            change_rule(&FREE_SPELLS, Duration::EndOfTurn),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();
