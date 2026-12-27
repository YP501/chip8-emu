use super::super::*;

#[test]
fn execute_opcode_call() {
    let mut cpu = Chip8::new();
    cpu.pc = 0x230;

    cpu.execute(Chip8::decode(0x2456));

    assert_eq!(cpu.sp, 1);
    assert_eq!(cpu.pc, 0x456);
    assert_eq!(cpu.stack[0], 0x230);
}