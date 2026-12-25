// Generated from the card store by `just card header`: notes go below the end marker.
//! Amphin Mutineer {3}{U}
//! Creature — Salamander Pirate, 3/3
//!
//! When this creature enters, exile up to one target non-Salamander creature. That creature's
//! controller creates a 4/3 blue Salamander Warrior creature token.
//! Encore {4}{U}{U} ({4}{U}{U}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread 2d318a925952, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Amphin Mutineer
static SALAMANDER_WARRIOR: CardDef = Token::SalamanderWarriorToken.card();

pub static CARD: CardDef = Printed::AmphinMutineer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Salamander)),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                create_tokens(controller_of(nth_target(0)), &SALAMANDER_WARRIOR, 1),
            ])),
        Ability::encore(
            mana("{4}{U}{U}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&SALAMANDER_WARRIOR]);
