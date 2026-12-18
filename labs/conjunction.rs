//! Learn monotone Boolean conjunctions from labeled binary feature masks.

fn fit(rows: &[(u32, bool)], width: u32) -> Result<Option<u32>, &'static str> {
    let limit = 1_u32.checked_shl(width).ok_or("unsupported width")?;
    let mut required = None;
    for &(x, positive) in rows {
        if x >= limit {
            return Err("feature mask outside domain");
        }
        if positive {
            required = Some(required.map_or(x, |m| m & x));
        }
    }
    if rows.iter().any(|&(x, y)| predict(required, x) != y) {
        return Err("no consistent hypothesis");
    }
    Ok(required)
}

fn predict(required: Option<u32>, x: u32) -> bool {
    required.is_some_and(|m| x & m == m)
}

fn self_test() {
    const WIDTH: u32 = 3;
    const N: u32 = 1 << WIDTH;
    let full = (1_u32 << N) - 1;
    let columns: Vec<u32> = (0..WIDTH)
        .map(|b| (0..N).filter(|x| (x >> b) % 2 == 1).map(|x| 1 << x).sum())
        .collect();
    let truth: Vec<u32> = std::iter::once(0)
        .chain((0..N).map(|subset| columns.iter().enumerate()
            .filter(|(b, _)| (subset >> b) % 2 == 1)
            .fold(full, |column, (_, selected)| column & selected)))
        .collect();
    let cases = 3_u32.pow(N);
    for mut case in 0..cases {
        let (mut yes, mut no) = (0, 0);
        let mut rows = Vec::new();
        for x in 0..N {
            match case % 3 {
                1 => { no |= 1 << x; rows.push((x, false)); }
                2 => { yes |= 1 << x; rows.push((x, true)); }
                _ => (),
            }
            case /= 3;
        }
        let candidates: Vec<_> = truth.iter().copied()
            .filter(|t| t & yes == yes && t & no == 0).collect();
        match fit(&rows, WIDTH) {
            Err(_) => assert!(candidates.is_empty()),
            Ok(model) => {
                assert!(!candidates.is_empty());
                let prediction: u32 = (0..N).filter(|&x| predict(model, x))
                    .map(|x| 1 << x).sum();
                assert_eq!(prediction, candidates.into_iter().fold(full, |a, b| a & b));
            }
        }
    }
    println!("passed {cases} partial labelings");
}

fn main() {
    if std::env::args().any(|a| a == "--test") {
        self_test();
    } else {
        let model = fit(&[(0b111, true), (0b101, true), (0b011, false)], 3).unwrap();
        println!("required={:03b}; prediction for 001={}", model.unwrap(), u8::from(predict(model, 1)));
    }
}
