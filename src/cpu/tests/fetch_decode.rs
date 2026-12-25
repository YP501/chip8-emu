use super::super::*;

#[test]
fn fetch_reads_opcode_and_advances_pc() {
    let mut cpu = Chip8::new();

    // First instruction
    cpu.memory[0x200] = 0x63;
    cpu.memory[0x201] = 0x2A;

    // Second instruction
    cpu.memory[0x202] = 0xA2;
    cpu.memory[0x203] = 0xF0;

    let first = cpu.fetch();
    assert_eq!(first, 0x632A);
    assert_eq!(cpu.pc, 0x202);

    let second = cpu.fetch();
    assert_eq!(second, 0xA2F0);
    assert_eq!(cpu.pc, 0x204);
}

#[test]
fn decode_split_opcode_fields() {
    let decoded = Chip8::decode(0x632A);

    assert_eq!(decoded.group, 6);
    assert_eq!(decoded.x, 3);
    assert_eq!(decoded.y, 2);
    assert_eq!(decoded.n, 0xA);
    assert_eq!(decoded.nn, 0x2A);
    assert_eq!(decoded.nnn, 0x32A);
}