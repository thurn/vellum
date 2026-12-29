// Generated from the card store by `just card header`: notes go below the end marker.
//! Balefang the Unslayable {3}{R}{R}
//! Legendary Creature — Demon Dragon, 5/5
//!
//! Flying, trample, protection from Angels and from Archons
//! Players can't gain life.
//! When Balefang enters, target opponent creates a tapped Baneslayer Angel token. The token is
//! goaded for the rest of the game. (It's a {3}{W}{W} 5/5 Angel creature with flying, first strike,
//! lifelink, and protection from Demons and from Dragons.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BANESLAYER_ANGEL: CardDef = unprinted_token_with_cost(
    "Baneslayer Angel",
    mana("{3}{W}{W}"),
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Angel]),
    Colors::WHITE,
    Some((5, 5)),
)
.keywords(
    Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::LIFELINK),
)
.abilities(&[Ability::static_ability(&LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[
        Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Demon))),
        Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Dragon))),
    ],
})])
.named_only()
.card();

pub static CARD: CardDef = Printed::BalefangTheUnslayable
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[
                Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Angel))),
                Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Archon))),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        when_enters(&sequence(&[
            create_tapped_tokens(target_player(), &BANESLAYER_ANGEL, 1),
            goad_those_for_the_game(),
        ]))
        .target(&TargetSpec::opponent()),
    ])
    .card()
    .creating(&[&BANESLAYER_ANGEL]);
