// Generated from the card store by `just card header`: notes go below the end marker.
//! Diaochan, Artful Beauty {3}{R}
//! Legendary Creature — Human Advisor, 1/1
//!
//! {T}: Destroy target creature of your choice, then destroy target creature of an opponent's
//! choice. Activate only during your turn, before attackers are declared.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiaochanArtfulBeauty
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(
            &const {
                during(
                    Some(Players::You),
                    TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
                )
            },
        )
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature_of_opponents_choice(),
        ])
        .effect(&sequence(&[destroy(target()), destroy(nth_target(1))]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DIAOCHAN: &str = Card::DiaochanArtfulBeauty;
    const ELK: &str = Prop::Vanilla;
    const BEARS: &str = Prop::GreenCreature;
    const FLIER: &str = Prop::Flier;
    const ASSAULT: &str = Card::RelentlessAssault;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Diaochan's opponent chooses the second creature")
            .battlefield(P0, &[DIAOCHAN, BEARS])
            .battlefield(P1, &[ELK, FLIER])
            .actions(&[
                ME.activates(DIAOCHAN, 0),
                ME.targets(ELK),
                THEM.targets(BEARS),
                Resolve,
                ME.tapped(DIAOCHAN, 1),
                THEM.has(Zone::Graveyard, ELK, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
                THEM.controls(FLIER, 1),
            ]),
        // The two targets come from two instances of the word "target", so one creature can be
        // both (see CR 601.2c).
        Scenario::new("Diaochan's opponent can choose the creature already chosen")
            .battlefield(P0, &[DIAOCHAN, BEARS])
            .battlefield(P1, &[ELK])
            .actions(&[
                ME.activates(DIAOCHAN, 0),
                ME.targets(ELK),
                THEM.targets(ELK),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
                ME.controls(BEARS, 1),
                ME.controls(DIAOCHAN, 1),
            ]),
        Scenario::new("Diaochan's controller chooses which opponent chooses")
            .seats(3)
            .battlefield(P0, &[DIAOCHAN])
            .battlefield(P1, &[ELK, FLIER])
            .battlefield(P2, &[BEARS])
            .actions(&[
                ME.activates(DIAOCHAN, 0),
                ME.targets(ELK),
                ME.chooses_player(Player(P2)),
                Player(P2).targets(FLIER),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
                THEM.has(Zone::Graveyard, FLIER, 1),
                Player(P2).controls(BEARS, 1),
                ME.controls(DIAOCHAN, 1),
            ]),
        Scenario::new("Diaochan still destroys the second creature once the first has left")
            .interaction(&[Card::Unsummon])
            .battlefield(P0, &[DIAOCHAN, BEARS])
            .battlefield(P1, &[ELK, Card::Island])
            .hand(P1, &[Card::Unsummon])
            .actions(&[
                ME.activates(DIAOCHAN, 0),
                ME.targets(ELK),
                THEM.targets(BEARS),
                THEM.casts(Card::Unsummon),
                THEM.targets(ELK),
                stack(0),
                THEM.has(Zone::Hand, ELK, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
        // The ability is its controller's, so the opponent may choose the hexproof Gladecover
        // Scout across the table and not their own Slippery Bogle.
        Scenario::new("Diaochan's opponent cannot choose their own hexproof creature")
            .interaction(&[Card::SlipperyBogle, Card::GladecoverScout])
            .battlefield(P0, &[DIAOCHAN, Card::GladecoverScout])
            .battlefield(P1, &[Card::SlipperyBogle])
            .actions(&[
                ME.activates(DIAOCHAN, 0),
                ME.targets(DIAOCHAN),
                THEM.targets(Card::GladecoverScout),
                Resolve,
                ME.has(Zone::Graveyard, DIAOCHAN, 1),
                ME.has(Zone::Graveyard, Card::GladecoverScout, 1),
                THEM.controls(Card::SlipperyBogle, 1),
            ]),
        // The only creature the ability can target is Diaochan herself, twice.
        Scenario::new("Diaochan destroys herself when no other creature can be targeted")
            .interaction(&[Card::SlipperyBogle])
            .battlefield(P0, &[DIAOCHAN])
            .battlefield(P1, &[Card::SlipperyBogle])
            .actions(&[
                ME.activates(DIAOCHAN, 0),
                Resolve,
                ME.has(Zone::Graveyard, DIAOCHAN, 1),
                THEM.controls(Card::SlipperyBogle, 1),
            ]),
        // Ruling 2013-09-20: only before the first declare attackers step of the turn.
        Scenario::new("The first declaration of attackers ends Diaochan's window")
            .interaction(&[ASSAULT])
            .hand(P0, &[ASSAULT])
            .battlefield(
                P0,
                &[
                    DIAOCHAN,
                    ELK,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.can_activate(DIAOCHAN, true),
                ME.passes(),
                ME.attacks_with(ELK),
                ME.done_attacking(),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.can_activate(DIAOCHAN, false),
                advance_to(1, TurnStep::PostcombatMain),
                ME.can_activate(DIAOCHAN, false),
                ME.casts(ASSAULT),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.can_activate(DIAOCHAN, false),
            ]),
        Scenario::new("Diaochan cannot activate during the opponent's precombat main phase")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[DIAOCHAN, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Prop::FlashCreature])
            .hand(P1, &[Prop::ColorlessCreature])
            .actions(&[
                THEM.casts(Prop::ColorlessCreature),
                stack(1),
                ME.can_activate(DIAOCHAN, false),
            ]),
    ];
}
