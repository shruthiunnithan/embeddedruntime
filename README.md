# Evaluating Rust from an Embedded Perspective 
### Microcontrollers
A microcontroller is a compact integrated circuit which can manage tasks within an embedded system using a CPU, memory, and peripherals. These devices are popular with embedded systems because they allow for hardware control without a complex operating system. 

Now, most of these devices use C as their standard language. This is not accidental, in fact it is due to a list of qualities C carries. C is a widely known language, but it is also great for low-level programming which allows for direct access of hardware registers and memory addresses. Due to its lack of a garbage collector, it executes with minimal runtime overhead. 

But there's another language which possesses similar qualities... Rust. Rust compiles to native machine code (just like C), does not have a garbage collector, and has little to none runtime overhead. In fact, Rust is also able to achieve memory and concurrency safety. 

So why not Rust? Let's find out through this project!

### Goal: Learn Rust and Evaluate it Against C on an Adafruit ESP32-S3 Feather!
The overall goal for this project is to evaluate Rust and its performance and trade-offs against C in embedded systems programming. 

The objectives for this project are to learn and become familiar with Rust, run Rust programs on the ESP32-S3 board, determine how to design comparable experiments between C and Rust, and evaluate the performance of the two languages through appropriate experiments. 

### Reproducing Results
Follow these steps to reproduce the results from this repo!
TODO