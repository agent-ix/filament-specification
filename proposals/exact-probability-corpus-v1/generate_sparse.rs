use ix_trace_rs::trace;
use sha2::{Digest, Sha256};
use std::fmt::Write;

const SEED: u64 = 0x4d595df4d0f33173;
const MULTIPLIER: u64 = 0x2545f4914f6cdd1d;
const TRANSIENTS: usize = 1_000;
const TARGET: usize = 1_000;
const FAILURE: usize = 1_001;

fn next(state: &mut u64) -> u64 {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    state.wrapping_mul(MULTIPLIER)
}

fn main() {
    print!("{}", generated_model());
}

fn generated_model() -> String {
    let mut permutation: Vec<usize> = (0..TRANSIENTS).collect();
    let mut state = SEED;
    for i in (1..TRANSIENTS).rev() {
        let j = (next(&mut state) % (i as u64 + 1)) as usize;
        permutation.swap(i, j);
    }

    let mut output = String::new();
    writeln!(&mut output, "dtmc").unwrap();
    writeln!(&mut output, "module SeededSparse").unwrap();
    writeln!(
        &mut output,
        "  state : [0..{FAILURE}] init {};",
        permutation[0]
    )
    .unwrap();
    for (index, current) in permutation.iter().enumerate() {
        let following = permutation.get(index + 1).copied().unwrap_or(TARGET);
        writeln!(
            &mut output,
            "  [] state = {current} -> 9/10:(state'={following}) + 1/10:(state'={FAILURE});"
        )
        .unwrap();
    }
    writeln!(&mut output, "endmodule").unwrap();
    writeln!(&mut output, "label \"target\" = state = {TARGET};").unwrap();
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[trace("FR-842-AC-2")]
    #[test]
    fn seeded_permutation_and_model_are_stable() {
        let source = generated_model();
        let checked_in = include_bytes!("models/seeded-sparse-1000.prism");
        assert!(source.starts_with("dtmc\nmodule SeededSparse\n  state : [0..1001] init 891;\n"));
        assert_eq!(source.as_bytes(), checked_in);
        assert_eq!(
            format!("{:x}", Sha256::digest(checked_in)),
            "057a87ad166ec7e0908912a06aa81d5cdd8c810bdd83a8a8388f53e7c54e9017"
        );
        assert_eq!(source.lines().count(), 1_005);
        assert_eq!(source.matches(" -> 9/10:").count(), TRANSIENTS);
        assert_eq!(source.matches(" + 1/10:").count(), TRANSIENTS);
        assert!(source.ends_with("endmodule\nlabel \"target\" = state = 1000;\n"));
    }
}
