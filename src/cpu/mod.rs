/// CHIP-8 virtual machine state.
/// Programs are loaded starting at `0x200`; instructions are 16-bit big-endian.
#[derive(Debug)]
pub struct Chip8 {
    memory: [u8; 4096],       // 4KB address space (0x000..0xFFF)
    v: [u8; 16],              // General-purpose registers V0..VF (VF = carry/flag)
    i: u16,                   // Index register for memory addresses
    pc: u16,                  // Program counter
    stack: [u16; 16],         // Subroutine return addresses
    sp: u8,                   // Stack pointer
    delay_timer: u8,          // Decrements at 60Hz while > 0
    sound_timer: u8,          // Decrements at 60Hz while > 0; triggers audio
    display: [bool; 64 * 32], // Monochrome 64x32 framebuffer
    keypad: [u8; 16],         // Hex keypad state (0x0..0xF)
}

/// Decomposed fields of a 16-bit CHIP-8 opcode.
/// `group`, `x`, `y`, and `n` hold 4-bit nibbles; `nn` is 8-bit; `nnn` is 12-bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodedOpcode {
    pub group: u8,
    pub x: u8,
    pub y: u8,
    pub n: u8,
    pub nn: u8,
    pub nnn: u16,
}

impl Chip8 {
    // Initialize Chip8 with default values
    pub fn new() -> Chip8 {
        Self {
            memory: [0; 4096],
            v: [0; 16],
            i: 0,
            pc: 0x200,
            stack: [0; 16],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            display: [false; 64 * 32],
            keypad: [0; 16],
        }
    }

    /// Fetch next opcode by reading next 2 bytes from memory.
    pub fn fetch(&mut self) -> u16 {
        let instruction_msb = self.memory[self.pc as usize];
        let instruction_lsb = self.memory[self.pc as usize + 1];

        // Combine two u8's into one u16 for the opcode
        let opcode = (instruction_msb as u16) << 8 | (instruction_lsb as u16);

        // Increment program counter with 2 bytes
        self.pc += 2;

        opcode
    }

    /// Decode 16 bit opcode into a `DecodedOpcode`.
    pub fn decode(opcode: u16) -> DecodedOpcode {
        DecodedOpcode {
            group: ((opcode & 0xF000) >> 12) as u8,
            x: ((opcode & 0x0F00) >> 8) as u8,
            y: ((opcode & 0x00F0) >> 4) as u8,
            n: (opcode & 0x000F) as u8,
            nn: (opcode & 0x00FF) as u8,
            nnn: opcode & 0x0FFF,
        }
    }

    /// Execute a single decoded CHIP-8 instruction.
    pub fn execute(&mut self, opcode: DecodedOpcode) {
        match opcode.group {
            0x0 => self.execute_0xxx(opcode),
            0x1 => self.execute_1xxx(opcode),
            0x2 => self.execute_2xxx(opcode),
            _ => {}
        }
    }

    /// Execute system and subroutine instructions (0xxx)
    fn execute_0xxx(&mut self, opcode: DecodedOpcode) {
        match opcode.nnn {
            // CLS: clear the display
            0x0E0 => {
                self.display = [false; 64 * 32];
            }
            // RET: return from a subroutine
            0x0EE => {
                self.sp -= 1;
                self.pc = self.stack[self.sp as usize];
            }
            // 0NNN: originally used as a jump to machine code at address `NNN`.
            // Ignored in modern emulators (NO-OP).
            _ => {}
        }
    }

    /// Execute jump instructions (1NNN)
    fn execute_1xxx(&mut self, opcode: DecodedOpcode) {
        // JP addr
        self.pc = opcode.nnn;
    }

    /// Execute subroutine call instructions (2nnn)
    fn execute_2xxx(&mut self, opcode: DecodedOpcode) {
        // CALL addr
        self.stack[self.sp as usize] = self.pc;
        self.sp += 1;
        self.pc = opcode.nnn;
    }
}

#[cfg(test)]
mod tests;