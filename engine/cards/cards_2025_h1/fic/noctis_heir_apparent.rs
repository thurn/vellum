// Generated from the card store by `just card header`: notes go below the end marker.
//! Noctis, Heir Apparent {W}{U}{B}
//! Legendary Creature — Human Noble, 2/3
//!
//! Whenever a creature you control enters during combat, you may attach target Equipment you
//! control to target creature you control.
//! Warp-Strike — {3}: Exile Noctis. Return it to the battlefield under its owner's control tapped
//! and attacking at the beginning of that player's next declare attackers step. It can't be blocked
//! that combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NoctisHeirApparent
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .triggers_while(&Condition::During {
                turn: None,
                point: TurnPoint::Phase(TurnPhase::Combat),
            })
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
            ])
            .effect(&may(you(), &attach(target(), nth_target(1)))),
        Ability::activated(Cost::mana(mana("{3}")))
            .effect(&sequence(&[exile(this()), delay_with(2, those())])),
        Ability::triggered(
            &Trigger::step(
                TurnStep::DeclareAttackers,
                Players::OwnerOf(Objects::Carried),
            )
            .next(),
        )
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: Some(Players::OwnerOf(Objects::Carried)),
                tapped: true,
                linked: false,
                attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(those()),
                    when: When::AsUsual,
                },
                Duration::EndOfCombat,
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Warp-Strike")])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
