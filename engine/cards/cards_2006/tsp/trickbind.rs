// Generated from the card store by `just card header`: notes go below the end marker.
//! Trickbind {1}{U}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Counter target activated or triggered ability. If a permanent's ability is countered this way,
//! activated abilities of that permanent can't be activated this turn. (Mana abilities can't be
//! targeted.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Trickbind
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::ability())
            .effect(&sequence(&[
                counter(target()),
                change_rule(
                    &RuleChange {
                        players: Players::EachPlayer,
                        what: Governed::ActivateAbilitiesOf(Objects::CounteredSources),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();
