#include <Arduino.h>
#include <esp_timer.h>
#include <stdint.h>

//AI assistance used to make this code comparable to the Rust version of the same benchmark.

// 32x32MM, 3 matrices, 4 bytes = 12kB 
#define N 32
#define WARMUP 10
#define ITERATIONS 200

// Global store to conserve the stack
static uint32_t mat_a[N][N];
static uint32_t mat_b[N][N];
static uint32_t mat_c[N][N];
static uint32_t cycles_log[ITERATIONS];

//Unlocked spinlock (for critical section)
static portMUX_TYPE crit_mux = portMUX_INITIALIZER_UNLOCKED;

//Xtensa cycle counter
static inline uint32_t read_ccount(void) {
    uint32_t ccount;
    __asm__ __volatile__("rsr.ccount %0" : "=a"(ccount));
    return ccount;
}

// Compiler barrier: essentially forcing compiler to execute all 200 multiplications in the RAM and keep cycle count out of MM
static inline void compiler_barrier(void) {
    __asm__ __volatile__("" ::: "memory");
}

// 32x32 MM
__attribute__((noinline))
void matmul(const uint32_t a[N][N], const uint32_t b[N][N], uint32_t c[N][N]) {
    for (int i = 0; i < N; i++) {
        for (int j = 0; j < N; j++) {
            uint32_t sum = 0;
            for (int k = 0; k < N; k++) {
                sum += a[i][k] * b[k][j];
            }
            c[i][j] = sum;
        }
    }
}

//Sanity check
uint32_t matrix_checksum(const uint32_t c[N][N]) {
    uint32_t sum = 0;
    for (int i = 0; i < N; i++) {
        for (int j = 0; j < N; j++) {
            sum += c[i][j];
        }
    }
    return sum;
}

void setup() {
    // Phase 1: Bootloader + C runtime + ESP-IDF hardware + FreeRTOS SMP init (all run before setup())
    int64_t boot_us = esp_timer_get_time();

    Serial.begin(115200);

    // Phase 2: Sketch serial initialization inside setup()
    int64_t after_hw_us = esp_timer_get_time();
    int64_t hw_init_us = after_hw_us - boot_us;
    int64_t ready_us = after_hw_us;

    delay(2000);

    for (int i = 0; i < N; i++) {
        for (int j = 0; j < N; j++) {
            mat_a[i][j] = (uint32_t)i * 31u + (uint32_t)j * 17u + 1u;
            mat_b[i][j] = (uint32_t)i * 13u + (uint32_t)j * 7u + 3u;
            mat_c[i][j] = 0u;
        }
    }

    // Warm up cache
    for (int w = 0; w < WARMUP; w++) {
        compiler_barrier();
        matmul(mat_a, mat_b, mat_c);
        compiler_barrier();
    }

    //MM Iterations
    for (int iter = 0; iter < ITERATIONS; iter++) {
        portENTER_CRITICAL(&crit_mux);
        compiler_barrier();
        uint32_t start = read_ccount();
        matmul(mat_a, mat_b, mat_c);
        uint32_t end = read_ccount();
        compiler_barrier();
        portEXIT_CRITICAL(&crit_mux);

        cycles_log[iter] = end - start;
    }

    uint32_t checksum = matrix_checksum(mat_c);

    
    Serial.printf(
        "# lang=c,cpu_mhz=%lu,matrix_n=%d,iters=%d,checksum=%lu,app_size=%lu,boot_us=%lld,hw_init_us=%lld,rtos_init_us=pre_setup,ready_us=%lld\n",
        (unsigned long)getCpuFrequencyMhz(), N, ITERATIONS,
        (unsigned long)checksum, (unsigned long)ESP.getSketchSize(),
        (long long)boot_us, (long long)hw_init_us, (long long)ready_us);
    Serial.println("lang,iter,cycles");
    for (int iter = 0; iter < ITERATIONS; iter++) {
        Serial.printf("c,%d,%lu\n", iter, (unsigned long)cycles_log[iter]);
    }
    Serial.println("# DONE");
}

void loop() {
    delay(1000);
}
