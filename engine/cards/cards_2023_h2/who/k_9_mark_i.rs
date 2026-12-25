// Generated from the card store by `just card header`: notes go below the end marker.
//! K-9, Mark I {U}
//! Legendary Artifact Creature — Robot Dog, 1/1
//!
//! Negative — As long as K-9 is untapped, other legendary creatures you control have ward {1}.
//! Affirmative — {1}{U}, {T}: Target legendary creature can't be blocked this turn.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (unread 7f4e69d79032, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::K9MarkI
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Negative"),
        FlavorWord::new(1, "Affirmative"),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
