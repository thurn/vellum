// Generated from the card store by `just card header`: notes go below the end marker.
//! Trait Doctoring {U}
//! Sorcery
//!
//! Change the text of target permanent by replacing all instances of one color word with another or
//! one basic land type with another until end of turn.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraitDoctoring
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&sequence(&[
            change_text(target(), TextWords::ColorsAndLandTypes, Duration::EndOfTurn),
            cipher(),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOCTORING: &str = Card::TraitDoctoring;
    const NACATL: &str = Card::WildNacatl;
    const FLIER: &str = Prop::Flier;
    const MOUNTAIN: TextWord = TextWord::LandType(Subtype::Mountain);
    const ISLAND: TextWord = TextWord::LandType(Subtype::Island);
    const PLAINS: TextWord = TextWord::LandType(Subtype::Plains);

    pub const SCENARIOS: &[Scenario] = &[
        // Cast Trait Doctoring on Wild Nacatl (changing Mountain -> Island) and encode it on a
        // flier. When the flier deals combat damage, cast a free copy on Wild Nacatl again
        // (changing Plains -> Island), giving it +2/+2 from P1's Island until end of turn.
        Scenario::new("Trait Doctoring changes a permanent's text and encodes on a creature")
            .interaction(&[NACATL])
            // An extra Island in hand keeps turn 1 from auto-advancing past postcombat main.
            .hand(P0, &[DOCTORING, Card::Island])
            .battlefield(P0, &[Card::Island, FLIER])
            .battlefield(P1, &[NACATL, Card::Island])
            .actions(&[
                THEM.pt(NACATL, 1, 1),
                ME.casts(DOCTORING),
                ME.targets(NACATL),
                Resolve,
                ME.chooses_word(MOUNTAIN),
                ME.chooses_word(ISLAND),
                ME.picks_up_to(FLIER),
                ME.has(Zone::Exile, DOCTORING, 1),
                THEM.pt(NACATL, 2, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FLIER),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(17),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, DOCTORING),
                ME.targets(NACATL),
                Resolve,
                ME.chooses_word(PLAINS),
                ME.chooses_word(ISLAND),
                THEM.pt(NACATL, 3, 3),
                ME.has(Zone::Exile, DOCTORING, 1),
                ME.has(Zone::Graveyard, DOCTORING, 0),
                advance_to(2, TurnStep::Upkeep),
                THEM.pt(NACATL, 1, 1),
            ]),
        // Declining to encode puts Trait Doctoring into the graveyard as usual.
        Scenario::new("Trait Doctoring can decline encoding and go to the graveyard")
            .hand(P0, &[DOCTORING])
            .battlefield(P0, &[Card::Island, FLIER, Card::Forest])
            .actions(&[
                ME.casts(DOCTORING),
                ME.targets(Card::Forest),
                Resolve,
                ME.chooses_word(TextWord::LandType(Subtype::Forest)),
                ME.chooses_word(ISLAND),
                ME.done_picking(),
                ME.has(Zone::Graveyard, DOCTORING, 1),
                ME.has(Zone::Exile, DOCTORING, 0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FLIER),
                advance_to(1, TurnStep::CombatDamage),
                stack(0),
            ]),
    ];
}
