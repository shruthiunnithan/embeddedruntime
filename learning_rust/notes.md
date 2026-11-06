# Week 5
- downloaded Rust on device + VSCode
- running programs with cargo and rustc (compiler)
  - cargo: build system and package manager (good for multi-file)
  - rustc: built-in Rust compiler
- running Rust on ESP32 
  - Feather = Xtensa processor (need to verify ASAP that it is compatible)
  - Use Espressif

# Week 6
- Why does Rust have faster runtimes?
  - No garbage collector, VM, or scheduler (much like C)
  - Unlike C, uses LLVM as primary backend for compiling
  - Not always faster than C (strengths: aliasing, monomorphization, iterators)
- Comparing perfomance of a simple program in both C and Rust (with help of AI)
    ![C](./guessing_game/c.png)
    ![Rust](./guessing_game/rust.png)
    - doesn't actually mean that Rust is slower in this case, just has a larger startup cost 
    - this larger cost guarantees better overflow protection
- GOAL NEXT WEEK: set up Rust on ESP32!!