use crate::common::*;

// A tournament-sized escrow:
// `count` people each deposit
// `entry` tokens. Still Open.
pub struct Crowd {
    pub terms: Terms,
    pub entrants: Vec<Depositor>,
    pub entry: u64,
}

impl Crowd {
    pub fn pool(&self) -> u64 {
        // entry amount * quantity of people = total token in pool
        self.entry * self.entrants.len() as u64
    }
}

pub fn open_crowd(s: &mut Setup, count: usize, entry: u64) -> Crowd {
    let terms = Terms::valid();
    create_escrow(s, &terms).assert_success();

    let mut entrants = Vec::new();
    for _ in 0..count {
        let who = new_depositor(s, entry);
        deposit(s, terms.escrow_id, &who, entry).assert_success();
        entrants.push(who);
    }
    Crowd {
        terms,
        entrants,
        entry,
    }
}

// Split `total` by shares in basis points (10_000 = 100%). Each share rounds down, so a few
// tokens of "dust" are left over. Settle demands an exact total, so the dust goes to first place.
pub fn split_prizes(total: u64, shares_bps: &[u64]) -> Vec<u64> {
    let mut prizes: Vec<u64> = shares_bps.iter().map(|bps| total * bps / 10_000).collect();
    let dust = total - prizes.iter().sum::<u64>();
    prizes[0] += dust;
    prizes
}
