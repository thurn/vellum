// Generated from the card store by `just card header`: notes go below the end marker.
//! Arzakon {W}{U}{B}{R}{G}
//! Legendary Planeswalker — Arzakon, loyalty 4
//!
//! +2: Arzakon deals 3 damage to any other target.
//! −3: Create a Black Lotus token. (It's a {0} artifact with "{T}, Sacrifice this token: Add three
//! mana of any one color.")
//! −7: Each player shuffles their hand and graveyard into their library, then draws seven cards.
//! Arzakon can be your commander.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLACK_LOTUS: CardDef = unprinted_token_with_cost(
    "Black Lotus",
    mana("{0}"),
    Supertypes::NONE,
    Types::ARTIFACT,
    Subtypes::of(&[]),
    Colors::NONE,
    None,
)
.abilities(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(3))])
.named_only()
.card();

pub static CARD: CardDef = Printed::Arzakon
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::any_target().other())
            .effect(&deal_damage_to_any_target(3)),
        Ability::activated(Cost::loyalty(-3)).effect(&create_tokens(you(), &BLACK_LOTUS, 1)),
        Ability::activated(Cost::loyalty(-7)).effect(&sequence(&[
            shuffle_into(
                each_player(),
                Objects::CardsIn {
                    players: &each_player(),
                    zones: &[Zone::Hand, Zone::Graveyard],
                },
            ),
            draw(each_player(), 7),
        ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card()
    .creating(&[&BLACK_LOTUS]);
