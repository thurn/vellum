// Generated from the card store by `just card header`: notes go below the end marker.
//! Thor, God of Thunder {3}{R}{R}
//! Legendary Creature — God Warrior Hero, 5/5
//!
//! Flying
//! When Thor enters, exile target Equipment, instant, or sorcery card from your graveyard. Until
//! the end of your next turn, you may play that card.
//! Whenever you cast a noncreature spell, Thor deals damage equal to that spell's mana value to any
//! target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ThorGodOfThunder
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    ]),
                    yours(),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ])),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaValue(Objects::TriggeredOn),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .card();
