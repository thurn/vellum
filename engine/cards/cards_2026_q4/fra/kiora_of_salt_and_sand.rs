// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora of Salt and Sand {1}{G}{U}
//! Legendary Creature — Merfolk Noble, 2/4
//!
//! Whenever you attack, if you've activated a loyalty ability this turn, untap target attacking
//! creature. It can't be blocked this turn.
//! Planeswalkers you control have "[−8]: Create an 8/8 blue Leviathan creature token with
//! hexproof."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kiora of Salt and Sand
static LEVIATHAN: CardDef = Token::LeviathanToken.keywords(Keywords::HEXPROOF).card();

const ACTIVATED_LOYALTY: Condition = Condition::Compare(
    Amount::Tally(
        Players::You,
        Tally::PlaneswalkerLoyaltyActivations,
        Span::ThisTurn,
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::KioraOfSaltAndSand
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .only_if(&ACTIVATED_LOYALTY)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
            ])))
            .effect(&sequence(&[
                Effect::Untap(target()),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                yours(),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::loyalty(-8)).effect(&create_tokens(you(), &LEVIATHAN, 1))])
    .card()
    .creating(&[&LEVIATHAN]);
