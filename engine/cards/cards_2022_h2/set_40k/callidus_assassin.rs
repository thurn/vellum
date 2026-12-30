// Generated from the card store by `just card header`: notes go below the end marker.
//! Callidus Assassin {4}{U}{B}
//! Creature — Human Shapeshifter Assassin, 3/3
//!
//! Flash
//! Polymorphine — You may have this creature enter tapped as a copy of any creature on the
//! battlefield, except it has "When this creature enters, destroy up to one other target creature
//! with the same name as this creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Rewrite;

pub static CARD: CardDef = Printed::CallidusAssassin
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::this_enters(
        Rewrite::EnterAsCopy {
            of: &Filter::Types(Types::CREATURE),
            zone: Zone::Battlefield,
            tapped: true,
            except: Some(ExceptIx::new(0)),
            when_you_do: None,
            duration: Duration::Indefinite,
            type_counters: &[],
        },
    ))])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[when_enters(&destroy(target())).target(
        &TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::SameNameAs(&Objects::This),
            ]),
        )
        .other(),
    )])
    .flavor_words(&[FlavorWord::new(0, "Polymorphine")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASSASSIN: &str = Card::CallidusAssassin;
    const BEARS: &str = Card::GrizzlyBears;
    const CLOUDSHIFT: &str = Card::Cloudshift;
    const MANA: &[&str] = &[
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the Assassin enters tapped as a copy and destroys the creature it copied")
            .battlefield(P0, MANA)
            .battlefield(P1, &[BEARS, Prop::Flier])
            .hand(P0, &[ASSASSIN])
            .actions(&[
                ME.casts(ASSASSIN),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.controls(BEARS, 1),
                ME.tapped(BEARS, 1),
                ME.pt(BEARS, 2, 2),
                ME.target_count(1),
                Resolve,
                ME.controls(BEARS, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.controls(Prop::Flier, 1),
            ]),
        Scenario::new("an Assassin that copies nothing enters untapped and destroys nothing")
            .battlefield(P0, MANA)
            .battlefield(P1, &[BEARS])
            .hand(P0, &[ASSASSIN])
            .actions(&[
                ME.casts(ASSASSIN),
                Resolve,
                ME.done_picking(),
                ME.tapped(ASSASSIN, 0),
                ME.pt(ASSASSIN, 3, 3),
                stack(0),
                THEM.controls(BEARS, 1),
            ]),
        Scenario::new("the trigger still destroys a namesake after the Assassin has left")
            .interaction(&[CLOUDSHIFT])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[ASSASSIN, CLOUDSHIFT])
            .actions(&[
                ME.casts(ASSASSIN),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.target_count(1),
                ME.casts(CLOUDSHIFT),
                Resolve,
                ME.done_picking(),
                ME.controls(ASSASSIN, 1),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
