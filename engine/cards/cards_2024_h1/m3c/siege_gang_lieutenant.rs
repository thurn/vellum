// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege-Gang Lieutenant {3}{R}
//! Creature — Goblin, 2/2
//!
//! Lieutenant — At the beginning of combat on your turn, if you control your commander, create two
//! 1/1 red Goblin creature tokens. Those tokens gain haste until end of turn.
//! {2}, Sacrifice a Goblin: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 628c4b1c13ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Siege-Gang Lieutenant
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::SiegeGangLieutenant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Commander,
                        Filter::Owned(&Players::You),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .lieutenant()
            .effect(&sequence(&[
                create_tokens(you(), &GOBLIN, 2),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Goblin))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&GOBLIN]);
