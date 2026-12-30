// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord Windgrace {2}{B}{R}{G}
//! Legendary Planeswalker — Windgrace, loyalty 5
//!
//! +2: Discard a card, then draw a card. If a land card is discarded this way, draw an additional
//! card.
//! −3: Return up to two target land cards from your graveyard to the battlefield.
//! −11: Destroy up to six target nonland permanents, then create six 2/2 green Cat Warrior creature
//! tokens with forestwalk.
//! Lord Windgrace can be your commander.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lord Windgrace
static CAT_WARRIOR: CardDef = Token::CatWarriorToken.keywords(Keywords::FORESTWALK).card();

pub static CARD: CardDef = Printed::LordWindgrace
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            discard(you(), 1),
            draw(you(), 1),
            if_then(
                Condition::Is(Objects::Discarded, Filter::Types(Types::LAND)),
                &draw(you(), 1),
            ),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::activated(Cost::loyalty(-11))
            .target(&TargetSpec::up_to(
                6,
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&sequence(&[
                destroy(target()),
                create_tokens(you(), &CAT_WARRIOR, 6),
            ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then, Join::Stop]),
        Wording::of(2).joined(&[Join::Then]),
    ])
    .card()
    .creating(&[&CAT_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
