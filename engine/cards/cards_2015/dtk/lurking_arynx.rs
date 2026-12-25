// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Arynx {4}{G}
//! Creature — Cat Beast, 3/5
//!
//! Formidable — {2}{G}: Target creature blocks this creature this turn if able. Activate only if
//! creatures you control have total power 8 or greater.
// End of the generated card header.
// Provisional (unread 68e0d3d3b03a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingArynx
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .only_if(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksIfAble {
                    blockers: target(),
                    attackers: this(),
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Formidable")])
    .card();
