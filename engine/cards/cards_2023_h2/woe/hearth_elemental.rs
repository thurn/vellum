// Generated from the card store by `just card header`: notes go below the end marker.
//! Hearth Elemental {5}{R}
//! Creature — Elemental, 4/5
//!
//! This spell costs {X} less to cast, where X is the number of cards in your graveyard that are
//! instant cards, sorcery cards, and/or have an Adventure.
//!
//! Stoke Genius {1}{R}
//! Sorcery — Adventure
//!
//! Discard your hand, then draw two cards. (Then exile this card. You may cast the creature later
//! from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This spell costs {X} less to cast, where X is the number of cards in your graveyard that are
/// instant cards, sorcery cards, and/or have an Adventure."
static LESS: RuleChange = RuleChange::costs_less_for_each(&Amount::Count(&cards_in(
    Zone::Graveyard,
    &you(),
    Filter::AnyOf(&[instant_or_sorcery(), Filter::HasAdventure]),
)));

pub static CARD: CardDef = card_with_shape(
    Card::HearthElemental,
    PrintedShape::HearthElemental,
    &[
        Printed::HearthElemental.abilities(&[Ability::rule_change(&LESS).on_the_stack()]),
        Printed::StokeGenius
            .abilities(&[Ability::spell().effect(&sequence(&[
                Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&you())),
                },
                draw(you(), 2),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
    ],
);
