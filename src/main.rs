mod cpu;

use cpu::Chip8;

fn main() {
    let mut cpu = Chip8::new();
    let opcode = Chip8::decode(cpu.fetch());
    cpu.execute(opcode);

    println!("CHIP-8 initialized (0xxx smoke check complete).");
}