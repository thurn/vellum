// Generated from the card store by `just card header`: notes go below the end marker.
//! Genestealer Patriarch {4}{U}
//! Creature — Tyranid, 4/4
//!
//! Genestealer's Kiss — Whenever this creature attacks, put an infection counter on target creature
//! defending player controls.
//! Children of the Cult — Whenever a creature with an infection counter on it dies, you create a
//! token that's a copy of that creature, except it's a Tyranid in addition to its other types.
// End of the generated card header.
// Provisional (unread 9c76a9cc653b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        with_counter(CounterKind::Infection),
    ])),
);

pub static CARD: CardDef = Printed::GenestealerPatriarch
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&add_counters(target(), CounterKind::Infection, 1)),
        Ability::triggered(&TRIGGER_0).effect(&create_copy_except(
            you(),
            that_card(),
            ExceptIx::new(0),
        )),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .flavor_words(&[
        FlavorWord::new(0, "Genestealer's Kiss"),
        FlavorWord::new(1, "Children of the Cult"),
    ])
    .excepts(&[CopyException(&[CopyChange::AddSubtype(Subtype::Tyranid)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PATRIARCH: &str = Card::GenestealerPatriarch;
    const GERALF: &str = Card::StitcherGeralf;
    const CORPSE: &str = Card::WalkingCorpse;
    const ZOMBIE: &str = "Zombie Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The token's X is one of its copiable values (CR 707.2), and it has died by the time
        // the trigger resolves.
        Scenario::new("Genestealer Patriarch copies a dead X/X Zombie token with its X")
            .interaction(&[Card::Murder, Card::StitcherGeralf])
            .hand(P0, &[Card::Murder])
            .battlefield(P0, &[PATRIARCH, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[GERALF, Card::Island, Card::Island, Card::Island])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[CORPSE, Card::Island, Card::Island])
            .actions(&[
                ME.passes(),
                THEM.activates(GERALF, 0),
                Resolve,
                THEM.picks_up_to(CORPSE),
                THEM.token_pt(ZOMBIE, 2, 2),
                // Out of the main phase, then past the beginning of combat.
                ME.passes(),
                ME.passes(),
                ME.attacks_with(PATRIARCH),
                ME.done_attacking(),
                ME.targets(ZOMBIE),
                Resolve,
                ME.casts(Card::Murder),
                ME.targets(ZOMBIE),
                Resolve,
                THEM.controls(ZOMBIE, 0),
                Resolve,
                ME.controls(ZOMBIE, 1),
                ME.token_pt(ZOMBIE, 2, 2),
            ]),
    ];
}
