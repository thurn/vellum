// Generated from the card store by `just card header`: notes go below the end marker.
//! Muddle, the Ever-Changing {2}{U}{R}
//! Legendary Creature — Elemental Otter Shapeshifter, 3/3
//!
//! Whenever you cast an instant or sorcery spell, Muddle becomes a copy of up to one target
//! nonlegendary creature you control until end of turn, except it has myriad. (Whenever it attacks,
//! for each opponent other than defending player, you may create a token copy that's tapped and
//! attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuddleTheEverChanging
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                    creature(),
                    yours(),
                ]),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
    ])
    .grants(&[Ability::myriad()])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card();
