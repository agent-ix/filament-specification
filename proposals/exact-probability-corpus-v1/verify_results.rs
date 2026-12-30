use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
struct Rational {
    numerator: String,
    denominator: String,
}

fn parse_reported_result(path: &Path) -> Rational {
    let contents = fs::read_to_string(path).expect("read exact tool output");
    let line = contents
        .lines()
        .find(|line| line.starts_with("Result"))
        .expect("tool output has a result line");
    let value = line
        .split_once(':')
        .expect("result line has a colon")
        .1
        .split_whitespace()
        .next()
        .expect("result line has a value");
    let (numerator, denominator) = value.split_once('/').expect("exact result is rational");
    Rational {
        numerator: numerator.to_owned(),
        denominator: denominator.to_owned(),
    }
}

fn power(value: u32, exponent: usize) -> String {
    let mut limbs = vec![1_u64];
    for _ in 0..exponent {
        let mut carry = 0_u64;
        for limb in &mut limbs {
            let product = *limb * u64::from(value) + carry;
            *limb = product % 1_000_000_000;
            carry = product / 1_000_000_000;
        }
        while carry != 0 {
            limbs.push(carry % 1_000_000_000);
            carry /= 1_000_000_000;
        }
    }
    let mut output = limbs.pop().expect("positive power has a limb").to_string();
    for limb in limbs.iter().rev() {
        output.push_str(&format!("{limb:09}"));
    }
    output
}

fn result_path(root: &Path, name: &str) -> PathBuf {
    root.join("results").join(name)
}

#[test]
fn every_manifest_model_and_property_input_is_retained() {
    let root = Path::new("proposals/exact-probability-corpus-v1");
    for name in [
        "models/deliver.prism",
        "models/deliver-even.prism",
        "models/nofault-1000.prism",
        "models/seeded-sparse-1000.prism",
        "models/deliver-min.props",
        "models/deliver-max.props",
        "models/deliver-even.props",
        "models/nofault-1000.props",
        "models/seeded-sparse-1000.props",
    ] {
        assert!(root.join(name).is_file(), "missing corpus input {name}");
    }
}

fn check_pair(root: &Path, stem: &str, numerator: &str, denominator: &str) {
    let expected = Rational {
        numerator: numerator.to_owned(),
        denominator: denominator.to_owned(),
    };
    for suffix in ["storm-2.0.0.log", "prism-4.12.log"] {
        let path = result_path(root, &format!("{stem}-{suffix}"));
        assert_eq!(parse_reported_result(&path), expected, "{}", path.display());
    }
}

#[test]
fn exact_tool_results_match_every_rational_oracle() {
    let root = Path::new("proposals/exact-probability-corpus-v1");
    check_pair(root, "deliver-min", "24", "25");
    check_pair(root, "deliver-max", "99", "100");
    check_pair(root, "deliver-even", "391", "400");
    check_pair(
        root,
        "nofault-1000",
        &power(9_999_999, 1_000),
        &power(10_000_000, 1_000),
    );
    check_pair(root, "seeded-sparse-1000", &power(9, 1_000), &power(10, 1_000));
}
