use super::super::*;

#[test]
fn execute_opcode_cls() {
    let mut cpu = Chip8::new();
    cpu.display = [true; 64 * 32];
    cpu.execute(Chip8::decode(0x00E0));

    assert_eq!(cpu.display, [false; 64 * 32]);
}

#[test]
fn execute_opcode_ret() {
    let mut cpu = Chip8::new();
    cpu.stack[0] = 0x0456;
    cpu.sp = 1;
    cpu.pc = 0x300;

    cpu.execute(Chip8::decode(0x00EE));
    assert_eq!(cpu.pc, 0x0456);
    assert_eq!(cpu.sp, 0);
}
