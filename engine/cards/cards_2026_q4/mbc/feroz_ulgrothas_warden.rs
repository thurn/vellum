// Generated from the card store by `just card header`: notes go below the end marker.
//! Feroz, Ulgrotha's Warden {3}{G}{W}{U}
//! Legendary Planeswalker — Feroz, loyalty 5
//!
//! +2: Create two 1/1 blue Bird creature tokens with flying.
//! 0: Draw a card. You may put a permanent card with mana value 4 or less from your hand onto the
//! battlefield.
//! −7: Create a Feroz's Ban token. (It's a {6} artifact with "Creature spells cost {2} more to
//! cast.")
//! Feroz, Ulgrotha's Warden can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Feroz, Ulgrotha's Warden
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

static FEROZS_BAN: CardDef = unprinted_token_with_cost(
    "Feroz's Ban",
    mana("{6}"),
    Supertypes::NONE,
    Types::ARTIFACT,
    Subtypes::of(&[]),
    Colors::NONE,
    None,
)
.abilities(&[Ability::rule_change(&RuleChange::spell_costs(
    Players::EachPlayer,
    Filter::Types(Types::CREATURE),
    SpellCost::More(2),
))])
.named_only()
.card();

pub static CARD: CardDef = Printed::FerozUlgrothasWarden
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&create_tokens(you(), &BIRD, 2)),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            draw(you(), 1),
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most(4)]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&create_tokens(you(), &FEROZS_BAN, 1)),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&BIRD, &FEROZS_BAN]);
