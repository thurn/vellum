// Generated from the card store by `just card header`: notes go below the end marker.
//! Run for Your Life {U}{R}
//! Instant
//!
//! One or two target creatures each gain haste until end of turn. They can't be blocked this turn
//! except by creatures with haste.
//! Escape—{2}{U}{R}, Exile four other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunForYourLife
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature().range(1, 2))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &blocked_by(
                        target(),
                        BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::HASTE)),
                    ),
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::escape(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Escape {
        cost: mana("{2}{U}{R}"),
        parts: &[CostPart::exile_other(4, Zone::Graveyard, Filter::Any)],
    }])
    .card();
