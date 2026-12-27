// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuffie, Materia Hunter {2}{R}
//! Legendary Creature — Human Ninja, 3/3
//!
//! Ninjutsu {1}{R} ({1}{R}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! When Yuffie enters, gain control of target noncreature artifact for as long as you control
//! Yuffie. Then you may attach an Equipment you control to Yuffie.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YuffieMateriaHunter
    .abilities(&[
        Ability::ninjutsu(mana("{1}{R}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                noncreature(),
            ])))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::Control],
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
                may_choose(
                    you(),
                    permanents(Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()])),
                    Prompt::new(Purpose::AttachWhich).most(1),
                ),
                attach(those(), this()),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YUFFIE: &str = Card::YuffieMateriaHunter;
    const SWORD: &str = Prop::Equipment;
    const RED: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Yuffie takes an unblocked attacker's place and equips her controller's only artifact",
        )
        .battlefield(P0, &[Prop::Vanilla, SWORD, RED, RED])
        .hand(P0, &[YUFFIE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.activates(YUFFIE, 0),
            ME.has(Zone::Hand, Prop::Vanilla, 1),
            Resolve,
            Resolve,
            ME.yes(),
            ME.pt(YUFFIE, 4, 4),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
        Scenario::new("Yuffie takes and attaches the opposing Equipment until she leaves")
            .battlefield(P0, &[RED; 3])
            .hand(P0, &[YUFFIE])
            .hand(P1, &[Prop::Removal])
            .battlefield(P1, &[SWORD, Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(YUFFIE),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(SWORD, 1),
                ME.pt(YUFFIE, 4, 4),
                THEM.casts(Prop::Removal),
                THEM.targets(YUFFIE),
                THEM.controls(SWORD, 1),
                ME.has(Zone::Hand, YUFFIE, 1),
            ]),
        Scenario::new("Returning Yuffie in response leaves her target under its owner's control")
            .battlefield(P0, &[RED; 3])
            .battlefield(
                P1,
                &[Prop::Artifact, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[YUFFIE])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(YUFFIE),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, YUFFIE, 1),
                THEM.controls(Prop::Artifact, 1),
            ]),
        Scenario::new("Losing Yuffie's target prevents attaching a different Equipment")
            .battlefield(P0, &[SWORD, Prop::Artifact, RED, RED, RED])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P0, &[YUFFIE])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(YUFFIE),
                Resolve,
                ME.targets(Prop::Artifact),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Artifact),
                Resolve,
                ME.has(Zone::Hand, Prop::Artifact, 1),
                ME.pt(YUFFIE, 3, 3),
            ]),
        Scenario::new("Yuffie can enter after normal combat damage without dealing it again")
            .battlefield(P0, &[Prop::Vanilla, RED, RED])
            .hand(P0, &[YUFFIE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(18),
                ME.activates(YUFFIE, 0),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(YUFFIE, 1),
                THEM.life(18),
            ]),
        Scenario::new("Yuffie takes over after first strike and deals normal combat damage")
            .interaction(&[Card::WhiteKnight])
            .battlefield(P0, &[Card::WhiteKnight, RED, RED])
            .hand(P0, &[YUFFIE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::WhiteKnight),
                advance_to(1, TurnStep::FirstStrikeDamage),
                THEM.life(18),
                ME.activates(YUFFIE, 0),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
            ]),
    ];
}
