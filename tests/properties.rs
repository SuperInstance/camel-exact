//! Seeded property campaign for camel-exact 0.3.0.
//!
//! Frozen in PRE-REGISTRATION.md. Zero third-party deps. This is the kill
//! battery. cargo-fuzz is not used here.

use camel_exact::{ExactError, Rat};
use std::cmp::Ordering;

const SEED: u64 = 0xC0FFEE20270001;
const SEEDED_PAIRS: usize = 8192;

struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.0
    }

    fn gen_range_i128(&mut self, lo: i128, hi: i128) -> i128 {
        let span = (hi - lo) as u128 + 1;
        lo + (self.next_u64() as u128 % span) as i128
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn hostile() -> [Rat; 8] {
    [
        Rat::from_int(0),
        Rat::from_int(1),
        Rat::from_int(-1),
        Rat::from_int(i128::MAX),
        Rat::from_int(i128::MIN),
        Rat::from_int(i128::MAX / 2),
        Rat::new(1, i128::MAX).unwrap(),
        Rat::new(-1, i128::MAX).unwrap(),
    ]
}

fn exhaustive_rats() -> Vec<Rat> {
    let mut out = Vec::new();
    for n in -12..=12 {
        for d in 1..=12 {
            out.push(Rat::new(n, d).expect("small grid constructs"));
        }
    }
    out
}

fn random_rat(rng: &mut Lcg) -> Rat {
    if rng.next_u64() % 5 == 0 {
        let h = hostile();
        return h[(rng.next_u64() as usize) % h.len()];
    }
    loop {
        let n = rng.gen_range_i128(-1_000_000, 1_000_000);
        let d = rng.gen_range_i128(1, 10_000);
        if let Ok(r) = Rat::new(n, d) {
            return r;
        }
    }
}

#[derive(Default)]
struct Tally {
    held: u64,
    total: u64,
}

impl Tally {
    fn check(&mut self, ok: bool) {
        self.total += 1;
        if ok {
            self.held += 1;
        }
    }
}

fn law_normalize(t: &mut Tally, r: Rat) {
    t.check(r.den() > 0);
    t.check(Rat::new(r.num(), r.den()) == Ok(r));
    if r.is_zero() {
        t.check(r.num() == 0 && r.den() == 1);
    } else {
        t.check(gcd_u128(r.num().unsigned_abs(), r.den() as u128) == 1);
    }
}

fn law_pair(t: &mut Tally, a: Rat, b: Rat, c: Rat) {
    law_normalize(t, a);
    law_normalize(t, b);

    match (a.add(b), b.add(a)) {
        (Ok(x), Ok(y)) => t.check(x == y),
        (Err(_), Err(_)) => t.check(true),
        _ => t.check(false),
    }
    match (a.mul(b), b.mul(a)) {
        (Ok(x), Ok(y)) => t.check(x == y),
        (Err(_), Err(_)) => t.check(true),
        _ => t.check(false),
    }

    // Freeze: laws are checked only when the named operations return Ok,
    // unless the law is itself a refusal. i128::MIN identities can refuse
    // because checked_neg cannot negate i128::MIN.
    if let Ok(v) = a.add(Rat::from_int(0)) {
        t.check(v == a);
    }
    if let Ok(v) = a.mul(Rat::from_int(1)) {
        t.check(v == a);
    }
    if let Ok(v) = a.sub(a) {
        t.check(v == Rat::from_int(0));
    }

    if a.is_zero() {
        t.check(a.div(a) == Err(ExactError::ZeroDenominator));
    } else {
        match a.div(a) {
            Ok(v) => t.check(v == Rat::from_int(1)),
            Err(ExactError::Overflow) => {}
            Err(_) => t.check(false),
        }
    }
    t.check(a.div(Rat::from_int(0)) == Err(ExactError::ZeroDenominator));

    t.check(a.cmp(&b) == b.cmp(&a).reverse());
    t.check(a.partial_cmp(&b) == Some(a.cmp(&b)));
    let _ = Ordering::Equal;

    if let Ok(sum) = a.add(b) {
        if let Ok(back) = sum.sub(b) {
            t.check(back == a);
        }
    }
    if !b.is_zero() {
        if let Ok(prod) = a.mul(b) {
            if let Ok(back) = prod.div(b) {
                t.check(back == a);
            }
        }
    }

    if let (Ok(ab), Ok(bc)) = (a.add(b), b.add(c)) {
        if let (Ok(left), Ok(right)) = (ab.add(c), a.add(bc)) {
            t.check(left == right);
        }
    }
    if let (Ok(ab), Ok(bc)) = (a.mul(b), b.mul(c)) {
        if let (Ok(left), Ok(right)) = (ab.mul(c), a.mul(bc)) {
            t.check(left == right);
        }
    }
}

#[test]
fn exhaustive_grid_laws() {
    let rats = exhaustive_rats();
    let n = rats.len();
    let mut t = Tally::default();
    let mut cases = 0u64;
    for i in 0..n {
        for j in 0..n {
            let c = rats[(i + j + 1) % n];
            law_pair(&mut t, rats[i], rats[j], c);
            cases += 1;
        }
    }
    println!(
        "exhaustive cases {cases}/{cases} laws_held {}/{} rats={n}",
        t.held, t.total
    );
    assert_eq!(t.held, t.total, "exhaustive law violation");
    assert_eq!(cases, (n * n) as u64);
}

#[test]
fn seeded_sample_laws() {
    let mut rng = Lcg::new(SEED);
    let mut t = Tally::default();
    for _ in 0..SEEDED_PAIRS {
        let a = random_rat(&mut rng);
        let b = random_rat(&mut rng);
        let c = random_rat(&mut rng);
        law_pair(&mut t, a, b, c);
    }
    println!(
        "seeded cases {SEEDED_PAIRS}/{SEEDED_PAIRS} laws_held {}/{}",
        t.held, t.total
    );
    assert_eq!(t.held, t.total, "seeded law violation");
}

#[test]
fn planted_overflow_refused() {
    let planted: [Result<Rat, ExactError>; 5] = [
        Rat::from_int(i128::MAX).add(Rat::from_int(1)),
        Rat::from_int(i128::MIN).sub(Rat::from_int(1)),
        Rat::from_int(i128::MAX).mul(Rat::from_int(2)),
        Rat::new(1, i128::MIN),
        Rat::parse_canonical("170141183460469231731687303715884105728/1"),
    ];
    let mut refused = 0usize;
    for (i, got) in planted.iter().enumerate() {
        let ok = *got == Err(ExactError::Overflow);
        println!("planted[{i}] overflow_refused={ok} got={got:?}");
        if ok {
            refused += 1;
        }
    }
    println!("overflow_refused {refused}/5");
    assert_eq!(refused, 5);
}

#[test]
fn min_identity_overflow_is_disclosed() {
    let min = Rat::from_int(i128::MIN);
    let sub = min.sub(min);
    let div = min.div(min);
    println!("min_sub_min={sub:?} min_div_min={div:?}");
    // Negative deliverable: these refuse rather than returning 0 or 1.
    assert_eq!(sub, Err(ExactError::Overflow));
    assert_eq!(div, Err(ExactError::Overflow));
    println!("min_identity_overflow_refused 2/2");
}

#[test]
fn hostile_compare_and_div() {
    let max = Rat::from_int(i128::MAX);
    let min = Rat::from_int(i128::MIN);
    assert!(min < max);
    assert_eq!(max.cmp(&min), Ordering::Greater);
    assert_eq!(
        Rat::from_int(1).div(Rat::from_int(0)),
        Err(ExactError::ZeroDenominator)
    );
    println!("hostile_compare_and_div 3/3");
}
