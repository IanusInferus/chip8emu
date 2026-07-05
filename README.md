# CHIP-8 Emulator in Rust

A CHIP-8 emulator written in Rust. I write this project to practice ancient-method coding in Rust.

![image.png](image.png)

## Features

*   **Cycle-Accurate Timers**: Decoupled CPU frequency and standard 60Hz Delay/Sound timers using precise accumulation to prevent time-drift or freezing.
*   **Input State Machine**: Accurately implements modern keypad quirks, ensuring blocking instructions (`Fx0A`) properly halt execution until key release.
*   **Audio Support**: Do a beep when the Sound Timer is active.

---

## Keybindings & Layout

The emulator maps the classic 4x4 hexadecimal keypad to standard QWERTY keyboards as shown below:

| CHIP-8 Keypad | QWERTY Mapping |
| :---: | :---: |
| `1` `2` `3` `C` | `1` `2` `3` `4` |
| `4` `5` `6` `D` | `Q` `W` `E` `R` |
| `7` `8` `9` `E` | `A` `S` `D` `F` |
| `A` `0` `B` `F` | `Z` `X` `C` `V` |

---

## Installation & Build

Make sure you have the Rust toolchain installed. If not, get it from [rustup.rs](https://rustup.rs/).

Clone the repository and build the project in release mode for optimal execution speed:

```bash
cargo build --release
```

---

## Reference

[Cowgod's Chip-8 Technical Reference v1.0](http://devernay.free.fr/hacks/chip8/C8TECH10.HTM)

[Guide to making a CHIP-8 emulator](https://tobiasvl.github.io/blog/write-a-chip-8-emulator/)

[CHIP-8 test suite](https://github.com/Timendus/chip8-test-suite)

[Chip-8 Program Pack](https://github.com/kripod/chip8-roms)
