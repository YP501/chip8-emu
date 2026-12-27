# chip8-emu

A CHIP-8 emulator written in Rust, focused on clean opcode decoding, modular CPU structure, and unit tests (work in progress).

## Status

- [x] `fetch` and `decode`
- [x] `0xxx` system/subroutine opcodes (`00E0` CLS, `00EE` RET, `0NNN` no-op)
- [x] Grouped unit tests under `src/cpu/tests/`
- [x] `1xxx` opcodes (`1NNN` JP addr)
- [x] `2xxx` opcodes (`2NNN` CALL addr)
- [ ] Control flow (skips, arithmetic, display, timers, keypad)
- [ ] ...

## Development

```bash
cargo test
cargo clippy
```

## License
MIT (see `LICENSE`).
