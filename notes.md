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
    ![C](./learning_rust/guessing_game/c.png)
    ![Rust](./learning_rust/guessing_game/rust.png)
    - doesn't actually mean that Rust is slower in this case, just has a larger startup cost 
    - this larger cost guarantees better overflow protection
- GOAL NEXT WEEK: set up Rust on ESP32!!

# Week 7
- Ran a simple LED test C program on Feather (using Arduino IDE)
  - ran similar test with Rust bare metal (with some help from AI)
    use following commands to run: 
    `source ~/export-esp.sh` 
    `cargo build --release`
    ```
    espflash flash --monitor --chip esp32s3 \         
    --port /dev/cu.[insert port] \
    target/xtensa-esp32s3-none-elf/release/rust_feather
    ```
- Running bare metal -> no OS
- Using Espressif -> uses FreeRTOS
- ^Would there be a difference in the evaluation between these two?

# Week 8
- Runtime in Embedded Systems?
  - Language: startup runtime to initialize stack pointer, zero out memory, flash RAM, set up interrupt vector table
  - Concurrency/Execution: RTOS runtime, async runtime
- Ensuring a good comparison
  - Going to run same loaded program (stressing CPU and peripherals) on both 
  - For Rust, do both bare-metal! (can try Espressif to make comparisons)
  - Make on chip measurements (refer to research with RaspberryPis)

# Week 9
- Evaluation : Matrix Multiplication 
  - Run 32 x 32 matrix on C, Rust (bare-metal and RTOS)
  - Python script to visualize results and examine summary stats
- C still dominates in speed, though several jitter cycles (due to disabling and enabling interrupts)
  - But what about memory? Is speed the only metric we should care about?
- Rust: bare-metal outperforms RTOS
  - No jitter for either, but bare-metal is faster (no context-switching)
  - Any application where RTOS is better suited?
- C FreeRTOS vs. Rust RTOS
- What other metrics can shed more light on this evalution? 