// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Maw {4}{B}{B}
//! Creature — Horror, 4/5
//!
//! Trample
//! If another creature would die, exile it instead.
//! Put a card exiled with this creature into its owner's graveyard: This creature gets +2/+2 until
//! end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidMaw
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::other_dies_to(
            &Filter::Types(Types::CREATURE),
            Zone::Exile,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::exiled_with_this_to_graveyard()])).effect(
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAW: &str = Card::VoidMaw;
    const ELK: &str = Prop::Vanilla;
    const FLIER: &str = Prop::Flier;
    const WRATH: &str = Card::DayOfJudgment;
    const TOKEN: &str = "Myr Token";
    const LEYLINE: &str = Card::LeylineOfTheVoid;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "Void Maw is put into your graveyard and the other creature is exiled."
        Scenario::new("Void Maw dies among creatures that it exiles")
            .interaction(&[WRATH])
            .battlefield(
                P0,
                &[
                    MAW,
                    FLIER,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[ELK])
            .hand(P0, &[WRATH])
            .actions(&[
                ME.casts(WRATH),
                Resolve,
                ME.has(Zone::Graveyard, MAW, 1),
                ME.has(Zone::Exile, FLIER, 1),
                THEM.has(Zone::Exile, ELK, 1),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
        // Whoever owns the exiled card, it goes to its owner's graveyard, and each pays once.
        Scenario::new("Void Maw exiles its blockers and grows for each")
            .battlefield(P0, &[MAW, ELK])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(MAW),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Exile, Prop::GreenCreature, 1),
                THEM.life(18),
                ME.activates(MAW, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                Resolve,
                ME.pt(MAW, 6, 7),
                ME.can_activate(MAW, false),
            ]),
        Scenario::new("Void Maw picks among the cards exiled with it and no other exiled card")
            .permanents(P0, &[Permanent::new(MAW).exiled_with(&[ELK, FLIER])])
            .exile(P1, &[Card::Swamp])
            .actions(&[
                ME.activates(MAW, 1),
                ME.picks(FLIER),
                ME.has(Zone::Graveyard, FLIER, 1),
                ME.has(Zone::Exile, ELK, 1),
                ME.activates(MAW, 1),
                ME.has(Zone::Graveyard, ELK, 1),
                Resolve,
                Resolve,
                ME.pt(MAW, 8, 9),
            ]),
        // A token that died is exiled and ceases to exist, so it can't pay.
        Scenario::new("Void Maw exiles no card for a token")
            .battlefield(P0, &[MAW])
            .interaction(&[Card::MyrMatrix])
            .permanents(P1, &[Permanent::token(TOKEN)])
            .hand(P1, &[Card::MyrMatrix])
            .actions(&[
                ME.attacks_with(MAW),
                THEM.chooses(DecisionKind::Blocker, TOKEN),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(TOKEN, 0),
                THEM.has_cards(Zone::Exile, 0),
                ME.can_activate(MAW, false),
            ]),
        // Ruling: a card that would go to a graveyard and is exiled instead is a new object, which
        // pays no more.
        Scenario::new("Void Maw's card that stays in exile for Leyline of the Void pays once")
            .interaction(&[LEYLINE])
            .permanents(P0, &[Permanent::new(MAW).exiled_with(&[ELK])])
            .battlefield(P1, &[LEYLINE])
            .actions(&[
                ME.activates(MAW, 1),
                ME.has(Zone::Exile, ELK, 1),
                ME.can_activate(MAW, false),
                Resolve,
                ME.pt(MAW, 6, 7),
            ]),
    ];
}
