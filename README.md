# Evaluating Rust from an Embedded Perspective 
### Microcontrollers
A microcontroller is a compact integrated circuit which can manage tasks within an embedded system using a CPU, memory, and peripherals. These devices are popular with embedded systems because they allow for hardware control without a complex operating system. 

Now, most of these devices use C as their standard language. This is not accidental, in fact it is due to a list of qualities C carries. C is a widely known language, but it is also great for low-level programming which allows for direct access of hardware registers and memory addresses. Due to its lack of a garbage collector, it executes with minimal runtime overhead. 

But there's another language which possesses similar qualities... Rust. Rust compiles to native machine code (just like C), does not have a garbage collector, and has low runtime overhead. In fact, Rust is also able to achieve memory and concurrency safety. 

So why not Rust? Let's find out through this project!

### Goal: Learn Rust and Evaluate it Against C on an Adafruit ESP32-S3 Feather!
The overall goal for this project is to evaluate Rust and its performance and trade-offs against C in embedded systems programming. 

The objectives for this project are to learn and become familiar with Rust, run Rust programs on the ESP32-S3 board, determine how to design comparable experiments between C and Rust, and evaluate the performance of the two languages through appropriate experiments. 


## Reproducing Results

First, clone this repository:
```zsh
git clone https://github.com/shruthiunnithan/embeddedruntime.git
cd embeddedruntime
```

#### Prerequisites
1. **Rust & Xtensa toolchain** (install standard Rust first if not installed, then `espup` + `espflash`):
   ```zsh
   cargo install espup espflash
   espup install
   ```
2. **Arduino IDE** with the **esp32** board package by Espressif Systems installed via Boards Manager.
   After downloading the IDE, navigate to the Boards Manager tab and search for esp32 by Espressif Systems (and verify that the Adafruit ESP32 Feather is in the list of devices). Install the package. 
3. Plug in the **Adafruit ESP32-S3 Feather** over USB-C and find its serial port:
   ```zsh
   ls /dev/cu.usb*
   ```
   You will receive a list of ports, you want to pick the one that looks like `/dev/cu.usbmodem[port number]`
4. Ensure you have Python3 and matplotlib installed

If you don't have a board, you can go ahead and run the following:
```zsh
python3 analyze_results.py --plot comparison.png
```
This will use results from my previous logs!

#### 1. Running Rust on Bare-Metal

```zsh
source ~/export-esp.sh
cd embeddedruntime/rust_feather/matmul
cargo build --release --bin matmul
espflash flash --monitor --chip esp32s3 --port /dev/cu.usbmodem[port number] \
  target/xtensa-esp32s3-none-elf/release/matmul | tee src/[result].txt
```
Substitute [port number] for your device and [result] with what you want to name the file.

Wait until `# DONE` prints, then press `CTRL+C`.

#### 2. RTOS Rust (`esp-rtos` + Embassy)

```zsh
source ~/export-esp.sh
cd embeddedruntime/rust_rtos_feather/matmul
cargo build --release
espflash flash --monitor --chip esp32s3 --port /dev/cu.usbmodem[port number] \
  target/xtensa-esp32s3-none-elf/release/rust_rtos_feather | tee [result].txt
```
Substitute [port number] for your device and [result] with what you want to name the file.

Wait until `# DONE` prints, then press `CTRL+C`.

#### 3. C (Arduino / FreeRTOS)
1. Open the **Arduino IDE**.
2. Create a new sketch on the IDE with the code from embeddedruntime/c_feather/matmul/matmul.ino
3. Verify **Tools** settings:
   - **Board:** Adafruit Feather ESP32-S3 
   - **Port:** /dev/cu.usbmodem[port number] you found earlier
   - **CPU Frequency:** `240MHz (WiFi)`
   - **USB Mode:** `Hardware CDC and JTAG`
   - **USB CDC On Boot:** `Enabled`
4. Click **Upload**, then make sure the **Serial Monitor** is closed so the port is free.
5. Run the following in the repository terminal:
   ```zsh
   espflash monitor --chip esp32s3 --port /dev/cu.usbmodem[port number] | tee c_feather/matmul/[result].txt
   ```
   Substitute [port number] for your device and [result] with what you want to name the file.

   After flashing if you don't see the live results, press **RESET** on the Feather or CTRL+R

   Press `CTRL+C` once `# DONE` prints.

#### 4. Evaluate & Plot
1. Go into embeddedruntime/
2. Run the following:
```zsh
python3 analyze_results.py rust_feather/matmul/src/[result].txt c_feather/matmul/[result].txt rust_rtos_feather/matmul/[result].txt --plot comparison.png
```