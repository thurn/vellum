// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi, Master of Time {2}{U}{U}
//! Legendary Planeswalker — Teferi, loyalty 3
//!
//! You may activate loyalty abilities of Teferi on any player's turn any time you could cast an
//! instant.
//! +1: Draw a card, then discard a card.
//! −3: Target creature you don't control phases out. (Treat it and anything attached to it as
//! though they don't exist until its controller's next turn.)
//! −10: Take two extra turns after this one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::TeferiMasterOfTime
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ActivateLoyaltyAbilities(Objects::This),
            when: When::AsInstant,
        }),
        Ability::loyalty(1).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::loyalty(-3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&phase_out(target())),
        Ability::loyalty(-10).effect(&sequence(&[extra_turn(you()), extra_turn(you())])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
