// Generated from the card store by `just card header`: notes go below the end marker.
//! Niko Aris {X}{W}{U}{U}
//! Legendary Planeswalker — Niko, loyalty 3
//!
//! When Niko Aris enters, create X Shard tokens. (They're enchantments with "{2}, Sacrifice this
//! token: Scry 1, then draw a card.")
//! +1: Up to one target creature you control can't be blocked this turn. Whenever that creature
//! deals damage this turn, return it to its owner's hand.
//! −1: Niko Aris deals 2 damage to target tapped creature for each card you've drawn this turn.
//! −1: Create a Shard token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static SHARD: CardDef = Token::ShardToken
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::This(CostAction::Sacrifice)],
    ))
    .effect(&sequence(&[scry(you(), 1), draw(you(), 1)]))])
    .card();

pub static CARD: CardDef = Printed::NikoAris
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&create_tokens_arriving(
            you(),
            &SHARD,
            Amount::X,
            Arrival::NONE,
        )),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                delay_with(2, target()),
            ])),
        // "Whenever that creature deals damage this turn": the creature is the one the +1
        // ability carries.
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Any,
                    DealtTo::Anything,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&return_to_hand(carried_object())),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Times(
                    2,
                    &Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                ),
            }),
        Ability::activated(Cost::loyalty(-1)).effect(&create_tokens(you(), &SHARD, 1)),
    ])
    .card()
    .creating(&[&SHARD]);
