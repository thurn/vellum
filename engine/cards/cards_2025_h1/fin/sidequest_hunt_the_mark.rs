// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidequest: Hunt the Mark {3}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, destroy up to one target creature.
//! At the beginning of your end step, if a creature died under an opponent's control this turn,
//! create a Treasure token. Then if you control three or more Treasures, transform this
//! enchantment.
//!
//! Yiazmat, Ultimate Mark
//! Legendary Creature — Dragon, 5/6
//!
//! {1}{B}, Sacrifice another creature or artifact: Yiazmat gains indestructible until end of turn.
//! Tap it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const AN_OPPONENTS_CREATURE_DIED: Condition = Condition::Compare(
    Amount::Tally(Players::EachOpponent, Tally::CreaturesDied, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

const THREE_TREASURES: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Treasure),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = card_with_shape(
    Card::SidequestHuntTheMark,
    PrintedShape::SidequestHuntTheMark,
    &[
        Printed::SidequestHuntTheMark.abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
                .effect(&destroy(target())),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&AN_OPPONENTS_CREATURE_DIED)
                .effect(&sequence(&[
                    create_tokens(you(), &TREASURE, 1),
                    if_then(THREE_TREASURES, &transform(this())),
                ])),
        ]),
        Printed::YiazmatUltimateMark.abilities(&[Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice_another(Filter::Types(
                Types::CREATURE.union(Types::ARTIFACT),
            ))],
        ))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ]))]),
    ],
)
.creating(&[&TREASURE]);
