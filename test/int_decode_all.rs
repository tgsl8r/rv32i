//! An integration test that decodes a real binary and checks against ground
//! truth decode
use rv32i::decode::decode;

const BIN: &[u8] = include_bytes!("data/all.bin");
const TXT: &str = include_str!("data/all.txt");

#[test]
fn matches_assembler_output() {
    let words: Vec<u32> = BIN
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
        .collect();
    let lines: Vec<&str> = TXT.lines().collect();
    assert_eq!(
        words.len(),
        lines.len(),
        "all.bin and all.txt must have one line per instruction"
    );

    for (word, line) in words.iter().zip(&lines) {
        let instr = decode(*word).unwrap_or_else(|e| panic!("{e} (expected {line})"));
        assert_eq!(instr.to_string(), *line, "word {word:#010x}");
    }
}
