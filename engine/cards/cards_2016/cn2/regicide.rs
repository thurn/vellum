// Generated from the card store by `just card header`: notes go below the end marker.
//! Regicide {B}
//! Instant
//!
//! Reveal this card as you draft it. The player to your right chooses a color, you choose another
//! color, then the player to your left chooses a third color.
//! Destroy target creature that's one or more of the colors chosen as you drafted cards named
//! Regicide.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regicide
    .abilities(&[
        Ability::drafting(&Drafting::RevealAndChooseColors),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::ColorNotedInDraft(Card::Regicide),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REGICIDE: &str = Card::Regicide;
    const SWAMP: &str = Card::Swamp;
    const LIONS: &str = Card::SavannahLions;
    const BEARS: &str = Card::GrizzlyBears;
    const GOBLIN: &str = Card::RagingGoblin;
    const WATCHWOLF: &str = Card::Watchwolf;
    const THOPTER: &str = Card::Ornithopter;
    const WHITE_BLUE_GREEN: Colors = Colors::WHITE.union(Colors::BLUE).union(Colors::GREEN);

    const fn cant_cast_regicide(player_is_the_opponent: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: if player_is_the_opponent { P1 } else { P0 },
            zone: Zone::Hand,
            card: REGICIDE,
            available: false,
        })
    }

    const fn chosen(colors: Colors) -> DraftNotes {
        DraftNotes {
            card: Card::Regicide,
            colors,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Without a draft, Regicide has no legal target and can't be cast")
            // The land gives its caster something else to do, so that they have priority.
            .hand(P0, &[REGICIDE, SWAMP])
            .battlefield(P0, &[SWAMP])
            .battlefield(P1, &[LIONS, BEARS])
            .actions(&[cant_cast_regicide(false)]),
        // The red creature and the colorless one are no targets.
        Scenario::new("Regicide destroys a creature of a color noted in its caster's draft")
            .noted_draft(P0, &[chosen(WHITE_BLUE_GREEN)])
            .hand(P0, &[REGICIDE])
            .battlefield(P0, &[SWAMP])
            .battlefield(P1, &[LIONS, BEARS, GOBLIN, THOPTER])
            .actions(&[
                ME.casts(REGICIDE),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(BEARS),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.controls(LIONS, 1),
                THEM.controls(GOBLIN, 1),
                THEM.controls(THOPTER, 1),
            ]),
        // A green and white creature passes where only one of its colors was chosen.
        Scenario::new("Regicide needs only one of a creature's colors to have been noted")
            .noted_draft(
                P0,
                &[chosen(
                    Colors::WHITE.union(Colors::BLUE).union(Colors::BLACK),
                )],
            )
            .hand(P0, &[REGICIDE])
            .battlefield(P0, &[SWAMP])
            .battlefield(P1, &[WATCHWOLF, BEARS, LIONS])
            .actions(&[
                ME.casts(REGICIDE),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(WATCHWOLF),
                Resolve,
                THEM.has(Zone::Graveyard, WATCHWOLF, 1),
                THEM.controls(BEARS, 1),
            ]),
        Scenario::new("The opponent's Regicide reads the colors of the opponent's own draft")
            .noted_draft(P0, &[chosen(Colors::RED)])
            .noted_draft(P1, &[chosen(WHITE_BLUE_GREEN)])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[REGICIDE])
            .battlefield(P1, &[SWAMP])
            .battlefield(P0, &[LIONS, BEARS, GOBLIN])
            .actions(&[
                THEM.casts(REGICIDE),
                THEM.deciding(DecisionKind::Target, 2),
                THEM.targets(LIONS),
                Resolve,
                ME.has(Zone::Graveyard, LIONS, 1),
                ME.controls(GOBLIN, 1),
            ]),
        Scenario::new("Another player's draft does not let Regicide be cast")
            .noted_draft(P0, &[chosen(WHITE_BLUE_GREEN)])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[REGICIDE, SWAMP])
            .battlefield(P1, &[SWAMP])
            .battlefield(P0, &[LIONS, BEARS])
            .actions(&[cant_cast_regicide(true)]),
        // A copy reads its own controller's draft, which here noted nothing.
        Scenario::new("A Regicide copied by a player who drafted none destroys nothing")
            .interaction(&[Card::Twincast])
            .noted_draft(P0, &[chosen(WHITE_BLUE_GREEN)])
            .hand(P0, &[REGICIDE])
            .battlefield(P0, &[SWAMP])
            .hand(P1, &[Card::Twincast])
            .battlefield(P1, &[Card::Island, Card::Island, BEARS])
            .actions(&[
                ME.casts(REGICIDE),
                THEM.casts(Card::Twincast),
                Resolve,
                THEM.controls(BEARS, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("A copied Regicide reads the colors its new controller noted")
            .interaction(&[Card::Twincast])
            .noted_draft(P0, &[chosen(WHITE_BLUE_GREEN)])
            .noted_draft(P1, &[chosen(Colors::GREEN)])
            .hand(P0, &[REGICIDE])
            .battlefield(P0, &[SWAMP])
            .hand(P1, &[Card::Twincast])
            .battlefield(P1, &[Card::Island, Card::Island, BEARS])
            .actions(&[
                ME.casts(REGICIDE),
                THEM.casts(Card::Twincast),
                Resolve,
                stack(1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
