use super::super::*;

#[test]
fn execute_opcode_jp() {
    let mut cpu = Chip8::new();
    cpu.pc = 0x202;

    cpu.execute(Chip8::decode(0x1456));

    assert_eq!(cpu.pc, 0x0456);
}