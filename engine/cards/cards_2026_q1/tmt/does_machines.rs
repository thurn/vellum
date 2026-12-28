// Generated from the card store by `just card header`: notes go below the end marker.
//! Does Machines {1}{U}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, mill two cards, draw two cards, then discard two cards.
//! {1}{U}: Level 2
//! When this Class becomes level 2, return up to two target artifact cards from your graveyard to
//! your hand.
//! {4}{U}: Level 3
//! At the beginning of combat on your turn, put three +1/+1 counters on target artifact you
//! control. If it isn't a creature, it becomes a 0/0 Robot creature in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DoesMachines
    .abilities(&[
        when_enters(&sequence(&[
            mill(you(), 2),
            draw(you(), 2),
            discard(you(), 2),
        ])),
        Ability::level(2, Cost::mana(mana("{1}{U}"))),
        Ability::becomes_class_level::<2>()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::level(3, Cost::mana(mana("{4}{U}"))),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .at_class_level(3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 3),
                if_then(
                    Condition::Not(&Condition::Is(
                        Objects::Target(SpecIx::new(0)),
                        Filter::Types(Types::CREATURE),
                    )),
                    &modify(
                        target(),
                        &[
                            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                            Modification::AddTypes(Types::CREATURE),
                            Modification::AddSubtype(Subtype::Robot),
                        ],
                        Duration::Indefinite,
                    ),
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(4).refers(&[(0, Reference::It)]),
    ])
    .card();
