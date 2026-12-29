// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Covenant {4}{B}{B}
//! Kindred Enchantment — Demon
//!
//! Whenever one or more Demons you control attack a player, you draw a card and lose 1 life.
//! At the beginning of your end step, create a 5/5 black Demon creature token with flying, then
//! mill two cards. If two cards that share all their card types were milled this way, sacrifice
//! this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Demonic Covenant
static DEMON: CardDef = Token::DemonTokenB55.keywords(Keywords::FLYING).card();

/// Exactly one of the milled cards is of this kind.
const fn only_one(of_the_type: &'static Objects) -> Condition {
    Condition::Compare(
        Amount::Count(of_the_type),
        Comparison::Equal,
        Amount::Fixed(1),
    )
}

/// "If two cards that share all their card types were milled this way": two cards were milled, and
/// every card type is on both or on neither.
const SAME_TYPES: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Count(&Objects::Milled),
        Comparison::Equal,
        Amount::Fixed(2),
    ),
    Condition::Not(
        &const { only_one(&const { matching(&Objects::Milled, Filter::Types(Types::ARTIFACT)) }) },
    ),
    Condition::Not(
        &const { only_one(&const { matching(&Objects::Milled, Filter::Types(Types::BATTLE)) }) },
    ),
    Condition::Not(
        &const { only_one(&const { matching(&Objects::Milled, Filter::Types(Types::CREATURE)) }) },
    ),
    Condition::Not(
        &const { only_one(&const { matching(&Objects::Milled, Filter::Types(Types::ENCHANTMENT)) }) },
    ),
    Condition::Not(
        &const { only_one(&const { matching(&Objects::Milled, Filter::Types(Types::KINDRED)) }) },
    ),
    Condition::Not(
        &const { only_one(&const { matching(&Objects::Milled, Filter::Types(Types::LAND)) }) },
    ),
    Condition::Not(
        &const { only_one(&const { matching(&Objects::Milled, Filter::Types(Types::PLANESWALKER)) }) },
    ),
    Condition::Not(
        &const { only_one(&const { matching(&Objects::Milled, Filter::Types(Types::INSTANT)) }) },
    ),
    Condition::Not(
        &const { only_one(&const { matching(&Objects::Milled, Filter::Types(Types::SORCERY)) }) },
    ),
]);

pub static CARD: CardDef = Printed::DemonicCovenant
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Demon),
                    Declared::at_least(1).at_player(),
                )
            },
        )
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            create_tokens(you(), &DEMON, 1),
            mill(you(), 2),
            if_then(SAME_TYPES, &sacrifice(this())),
        ])),
    ])
    .wordings(&[
        Wording::of(0).says_you_at(&[0]).joined(&[Join::And]),
        Wording::of(1).joined(&[Join::Then, Join::Stop]),
    ])
    .card()
    .creating(&[&DEMON]);
