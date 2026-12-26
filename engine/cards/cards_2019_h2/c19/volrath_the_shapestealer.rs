// Generated from the card store by `just card header`: notes go below the end marker.
//! Volrath, the Shapestealer {2}{B}{G}{U}
//! Legendary Creature — Phyrexian Shapeshifter, 7/5
//!
//! At the beginning of combat on your turn, put a -1/-1 counter on up to one target creature.
//! {1}: Until your next turn, Volrath becomes a copy of target creature with a counter on it,
//! except it's 7/5 and it has this ability.
// End of the generated card header.
// Provisional (unread 3e0b31c4d042, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolrathTheShapestealer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), with_any_counter()]),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::UntilYourNextTurn,
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(7, 5),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), with_any_counter()]),
        ))
        .effect(&Effect::BecomeCopy {
            objects: this(),
            of: target(),
            except: Some(ExceptIx::new(0)),
            duration: Duration::UntilYourNextTurn,
        })])
    .card();
