// Generated from the card store by `just card header`: notes go below the end marker.
//! Nefarious Lich {B}{B}{B}{B}
//! Enchantment
//!
//! If damage would be dealt to you, exile that many cards from your graveyard instead. If you
//! can't, you lose the game.
//! If you would gain life, draw that many cards instead.
//! When this enchantment leaves the battlefield, you lose the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NefariousLich
    .abilities(&[
        Ability::replacing(&Replacement::damage_exiles_from_graveyard_or_loses(
            &DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Players(Players::You)),
                combat: None,
            },
        )),
        Ability::replacing(&Replacement::draws_instead_of_gaining(Players::You)),
        Ability::triggered(&Trigger::LEAVES).effect(&lose_game(you())),
    ])
    .wordings(&[Wording::of(2).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The opponent has Lightning Bolt and its mana in their main phase.
    const fn bolted(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::NefariousLich])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
    }

    pub const SCENARIOS: &[Scenario] = &[
        bolted("you choose the cards exiled instead of the damage")
            .graveyard(P0, &[Card::Forest, Card::Island, Card::Swamp, Card::Plains])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                Resolve,
                ME.picks(Card::Forest),
                ME.picks(Card::Island),
                ME.picks(Card::Swamp),
                ME.life(20),
                ME.has(Zone::Graveyard, Card::Plains, 1),
                ME.has_cards(Zone::Exile, 3),
            ]),
        bolted("you lose the game when your graveyard holds too few cards")
            .graveyard(P0, &[Card::Forest, Card::Island])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                Resolve,
                wins(THEM),
            ]),
        // It is no prevention effect (see CR 614.1a), so it applies to this damage too.
        bolted("damage that can't be prevented exiles cards instead")
            .interaction(&[Card::LightningBolt, Card::LeylineOfPunishment])
            .battlefield(P1, &[Card::Mountain, Card::LeylineOfPunishment])
            .graveyard(P0, &[Card::Forest, Card::Island, Card::Swamp])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                Resolve,
                ME.life(20),
                ME.has_cards(Zone::Exile, 3),
                ME.has_cards(Zone::Graveyard, 0),
            ]),
        bolted("two of them exile cards for the damage once")
            .battlefield(P0, &[Card::NefariousLich, Card::NefariousLich])
            .graveyard(P0, &[Card::Island; 5])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                Resolve,
                ME.life(20),
                ME.has_cards(Zone::Graveyard, 2),
            ]),
        // Revitalize: "You gain 3 life. Draw a card."
        Scenario::new("you draw that many cards instead of gaining life")
            .interaction(&[Card::Revitalize])
            .battlefield(P0, &[Card::NefariousLich, Card::Plains, Card::Plains])
            .hand(P0, &[Card::Revitalize])
            .library(P0, &[Card::Island; 6])
            .actions(&[
                ME.casts(Card::Revitalize),
                Resolve,
                ME.life(20),
                ME.has_cards(Zone::Hand, 4),
            ]),
    ];
}
