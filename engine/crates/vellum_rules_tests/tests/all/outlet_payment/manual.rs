//! Mana left in the pool after one manual payment step.

use super::{CARDS, ISLAND, RITE, ROCK, SAC_ARTIFACT, SPAWN};
use crate::cast::Game;
use crate::facade::card::{ManaColor, ManaCost};
use crate::facade::mana::{self, ManualOption, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{ManaPool, Zone};
use crate::facade::{Bitboard, Profile};

/// [CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064): "From there, it can be used
/// to pay costs immediately, or it can stay in the player's mana pool as unspent mana."
/// An outlet in the deck enables a separate check before spending, even when the outlet
/// is still in the library. Exercise the same sources with and without that check.
#[test]
fn manual_payment_keeps_unspent_mana() {
    for outlet in [false, true] {
        let mut deck = vec![
            (12, ISLAND.name),
            (1, RITE.name),
            (1, SPAWN.name),
            (1, ROCK.name),
        ];
        if outlet {
            deck.push((1, SAC_ARTIFACT.name));
        }
        let mut g = Game::with(&CARDS, &deck, Profile::EXACT);
        let p = g.me;
        g.give(p, RITE.name, Zone::Battlefield);
        let spawn = g.give(p, SPAWN.name, Zone::Battlefield);
        let rock = g.give(p, ROCK.name, Zone::Battlefield);
        g.give(p, ISLAND.name, Zone::Battlefield);
        crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();

        // Find both sources with a generic cost, then try each against the different
        // amounts a caller may still owe. The Rite gives the Spawn a tap ability, so
        // its sacrifice is a separate activation that chooses its own color.
        let generic = vellum_card::mana("{1}");
        let options =
            mana::manual_options(&g.s, &g.t, p, generic, Bitboard::EMPTY, Paying::NOTHING).unwrap();
        let sacrifice = options
            .iter()
            .copied()
            .find(|opt| matches!(*opt, ManualOption::Activate { slot, .. } if slot == spawn))
            .expect("the Spawn can sacrifice itself for one colorless mana");
        let tap = ManualOption::Mana {
            slot: rock,
            color: ManaColor::Colorless,
        };
        assert!(options.as_slice().contains(&tap));
        for (option, produced) in [(tap, 2), (sacrifice, 1)] {
            for (cost, spent) in [
                (vellum_card::mana("{U}"), None),
                (ManaCost::NONE, None),
                (generic, Some(ManaColor::Colorless)),
            ] {
                let mut s = g.s;
                let result = mana::manual_pay(
                    &mut s,
                    &g.t,
                    &mut Sink::off(),
                    p,
                    cost,
                    option,
                    Paying::NOTHING,
                )
                .unwrap();
                let ctx = format!("outlet {outlet}, {option:?}, cost {cost:?}");
                let mut pool = ManaPool::default();
                pool[ManaColor::Colorless] = produced - u8::from(spent.is_some());
                assert_eq!(s.player(p).mana(), pool, "{ctx}");
                let remaining = if spent.is_some() {
                    ManaCost::NONE
                } else {
                    cost
                };
                assert_eq!(result, (remaining, spent), "{ctx}");
            }
        }
    }
}
