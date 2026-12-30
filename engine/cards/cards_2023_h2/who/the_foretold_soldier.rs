// Generated from the card store by `just card header`: notes go below the end marker.
//! The Foretold Soldier {2}{G}{G}
//! Creature — Alien Zombie Soldier, 6/6
//!
//! This creature must be blocked if able.
//! This creature can't be blocked by more than one creature.
//! Whenever this creature deals damage, exile it face down. It becomes foretold.
//! Foretell {1}{G} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheForetoldSoldier
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
                Objects::This,
            ))),
            become_foretold(owner_of(those()), those()),
        ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{G}"))])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
