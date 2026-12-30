// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi, Temporal Archmage {4}{U}{U}
//! Legendary Planeswalker — Teferi, loyalty 5
//!
//! +1: Look at the top two cards of your library. Put one of them into your hand and the other on
//! the bottom of your library.
//! −1: Untap up to four target permanents.
//! −10: You get an emblem with "You may activate loyalty abilities of planeswalkers you control on
//! any player's turn any time you could cast an instant."
//! Teferi, Temporal Archmage can be your commander.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may activate loyalty abilities of planeswalkers you control on any player's turn any time
/// you could cast an instant."
static AS_AN_INSTANT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ActivateLoyaltyAbilities(permanents(Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ]))),
    when: When::AsInstant,
};

pub static EMBLEM: CardDef = card(
    "Teferi, Temporal Archmage Emblem",
    &[Face::EMPTY.abilities(&[Ability::rule_change(&AS_AN_INSTANT)])],
);

pub static CARD: CardDef = Printed::TeferiTemporalArchmage
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(2),
            take: taken_into_hand(1),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        }),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::up_to(4, TargetKind::Permanent, Filter::Any))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::loyalty(-10)).effect(&get_emblem(you(), &EMBLEM)),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&EMBLEM]);
