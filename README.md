# ASR6601 PAC

Peripheral Access Crate for the ASR6601 LPWAN SoC (Arm China STAR-MC1),
generated with `svd2rust` 0.37.1 + `form` 0.13.0.

## Source layout and regeneration

`svd/peripherals/*.yaml` plus `svd/svd.yaml` are canonical. `svd/ASR6601.svd`
is generated (git-ignored) and `src/` is generated from it. Never hand-edit
generated files:

```sh
python3 svd/yaml2svd.py svd -o svd/ASR6601.svd
bash run.sh            # svd2rust + form + cargo fmt
cargo check
cargo check --features rt
```

Reference documents used for this work live in `documents/`:

| File | Role |
|---|---|
| `ASR6601_Reference_Manual_V1.5.0.pdf` | Canonical register reference (English) |
| `ASR6601_Reference_Manual_V1.3.0.pdf` | Older manual, kept for history |
| `ASR6601_Datasheet_V1.7.0_EN.pdf` | Pinout/electrical data; contains no register definitions |
| `ASR6601_GPIO_MUX_Table_V1.1.pdf` | Per-pin alternate-function mapping |
| `tremo.svd` / `TREMO.h` | Official vendor SVD v1.6.2 and its generated header |
| `tremo_regs.h` | SDK v1.6.2 register structs |
| `tremo_dma.h` | SDK v2.0 DMA register map (full DesignWare view) |
| `algorithm.h` / `sec_regs.h` | SDK v2.0 crypto (`SAE`/`RNG`) register structs and bases |

## Vendor SVD problems (`documents/tremo.svd`)

The official SVD was used as a cross-check, not as ground truth. Defects found:

* **QSPI fields are copy-paste noise.** Every register carries the same
  `ADDRFAULTEN` bit 0; only `QSPI_ABR` differs, with unrelated power bits.
  The QSPI peripheral was removed from this PAC until a trusted source exists.
* **Wrong interrupts for crypto.** `SAE` and `RNG` report `SEC:0`; the manual
  interrupt table gives `sac:30` and no interrupt for the random generator.
* **Missing `I2C2`.** The SVD omits it; the manual memory map (`0x40015000`),
  register chapter (`I2Cx, x=0,1,2`) and IRQ 5 prove it exists.
* **DMA is a flat subset.** `DMAC0/1` expose only `SAR/DAR/LLP/CTL/CFG` per
  channel as 32-bit registers; the manual (§21.8) defines 64-bit layouts and
  the SDK driver uses the full DesignWare map.
* **`DMA_CFG0@0x148` is misnamed.** It is channel 3's `CFG` register.
* **`STATUS_DST_TRAN` description says “source…”.** Copy-paste of the SRC entry.
* **GPIO `INT_CR`/`FR` packing contradicts the manual.** The SVD packs
  `POS[15:0]`/`NEG[31:16]`; the manual interleaves `POS@2n`/`NEG@2n+1`.
* **`GPIOD_AFRH` copied from port A.** The SVD uses 4-bit fields; the manual
  (§11.14.17) defines 3-bit fields for Port D pins 8–15.
* **RM table typo inherited:** `DMA_MaskDstTran@0x300` should read
  `STATUS_DST_TRAN`; `SINC`/`DINC` print `10: no change` twice (second is 11);
  `CFG` lists two “Bit 18” entries (`SRC_HS_POL@19`, `DST_HS_POL@18` per the
  header row); `CTL` labels bits 24–23 “SMS” where it means `DMS`.

## Mismatches between references

The manual, the vendor SVD/headers, and the SDK disagree in places. Notable cases:

* **GPIO `0x28/0x2C`:** manual + `TREMO.h` + SVD say `INT_CR`/`FR`;
  the SDK says `ICR`/`IFR`.
* **LORAC `0x100–0x118`:** manual + `TREMO.h` + SVD say `LORAC_CR0…`;
  the SDK says `CR0…`.
* **RTC `0x00`:** manual says `RTC_CR`; SDK + SVD + `TREMO.h` say `CTRL`.
* **RTC long names:** manual `PPMADJUST`, `CYC_MAX_VALUE`, `ASYNDATA`,
  `SUB_SECOND`, `CYC_CNT_VALUE`, `ALARMx_SUB`; SDK/SVD use longer variants
  (`PPM_ADJUST`, `ASYN_DATA`, …).
* **EFC names:** manual `PROG_DATAx`, `SERIAL_NUM_*`, `OPTION_EXE_ONLY_*`,
  `OPTION_WR_PROTECT_*`, `OPTION_SECURE_*`; SDK/SVD abbreviate
  (`PROGRAM_DATAx`, `SN_*`, `OPTION_EO/WP/SEC_*`).
* **Basic timer:** memory map + IRQ + RCC bits say `BASICTIM`;
  chapter 17 and register prefix say `BSTIM`.
* **EFC factory window (`0x20–0x38`):** SDK/SVD/`TREMO.h` document
  `CHIP_PATTERN`, `IP_TRIM_L/H`, `TEST_INFO_L/H`; the manual marks the range
  `RESERVED`.
* **SEC layout:** SDK packs `SR`/`FILTERx` contiguously; `TREMO.h` + SVD place
  `SR@0x0C`, `FILTER2@0x024` with reserved gaps. No manual chapter exists.
* **AFEC base:** SDK-derived sources used `0x40008200`; memory map +
  `TREMO.h` + SVD use `0x40008000` with registers at `+0x200`.
* **SCC ghost:** `SCC_*` clock/reset/status bits exist in SVD/SDK/`TREMO.h`
  (e.g. `CGR0:9`, `RST0:19`, `SR1:14`) for a block with no base address, no
  IRQ, no driver, and zero manual mentions. Omitted.
* **RM V1.5.0 has no chapters** for `PWR`, `I2S`, `DAC`, `LCD`, `WDG`, `IWDG`,
  `CRC`, `QSPI`, `SEC`, `SAE`, `RNG`, `AFEC`; those follow SDK/SVD/`TREMO.h`.
  The datasheet adds no register information (pinout/electrical only).

## Conventions adopted

* **Manual V1.5.0 is canonical for names.** SVD/SDK spellings give way to it.
* **Peripheral prefix is stripped** (`RCC_CR0` → `rcc::cr0`, `GPIOx_OER` →
  `gpioa::oer`), following STM32 PAC practice and the SDK. Modules already
  namespace registers, so the prefix would only stutter.
* **Shared instances use `derivedFrom`** (`UART1–3` from `UART0`, …).
  `GPTIM1–3` are an exception at the peripheral level because their `OR`
  remap layout differs; their other registers derive individually from
  `GPTIM0`.
* **64-bit layout where the manual defines it** (DMA `SAR/DAR/LLP/CTL/CFG`,
  status/mask/clear words generate `u64` accessors).
* **Uniform numeric enums are shared** (`stm32f4` precedent): GPIO `FUN0–7`
  (MUX-table values; per-pin meaning stays in the MUX document),
  `STOP3_WU_SEL` pin groups, DMA transfer modes/sizes/widths/masters/locks.
* **Overlapping alternate-function fields are published together.** GPTIM
  `CCMR1/2` exposes both the input-capture (`ICxPSC`, `ICxF`) and
  output-compare (`OCxFE`, `OCxPE`, `OCxM`, `OCxCE`) views of the same bits;
  `CCxS` selects which view is active.
* **Write-clear semantics come from the reference manual.** GPTIM `SR` flags
  are `zeroToClear`; ADC `ISR`, I2C `SR` error/status flags, RCC `RST_SR`,
  EFC `SR`, and GPIO `FR` flags are `oneToClear` where the manual states it.
* **Used AFEC analog-window registers are named individually** (`ANALOG_02`,
  `ANALOG_03`, …) at `base + index * 4`. Only the indices referenced by vendor
  drivers are published. Their bit fields are named from the literal shifts in
  `tremo_rcc.c`, `tremo_pwr.c`, `tremo_adc.c`, and `tremo_dac.c`; those names
  are descriptive and do not come from the manual or vendor SVD.
* **No invented documentation.** Registers without a trusted field source stay
  bare; reserved regions are not published as registers.
* **Crypto ARAM windows are register-backed views.** `CRYPTO_ARAM_MIX` and
  `CRYPTO_ARAM_ALONG` are mapped as 1024-word register arrays, together with
  named PKA, ECC and SHA operand views at the same base addresses matching the
  layouts in `documents/algorithm.h`. The views overlap because the crypto
  engine reuses the ARAM per algorithm; select the view matching the active
  command.

## Hardware verification

The following was checked on an ASR6601SE:

* **GPTIM `OR` layouts differ by instance** and match RM v1.5.0:
  GPTIM0 `ETR_RMP[10:7]`, `TI3_RMP[6:4]`, `TI0_RMP[3:0]`;
  GPTIM1 `TI2_RMP[1:0]`;
  GPTIM2 `ETR_RMP[9:7]`, `TI1_RMP[6:5]`, `TI0_RMP[4:0]`;
  GPTIM3 `ETR_RMP[6:3]`, `TI0_RMP[2:0]`.
  Each instance therefore has its own PAC register block: non-`OR` registers
  are derived from `GPTIM0`, while `OR` carries the instance-specific field
  layout.
* **GPTIM `SR`** zero-to-clear behavior confirmed.
* **ADC `ISR`** write-1-to-clear behavior confirmed.
* **RCC `RST_SR`** write-1-to-clear behavior confirmed after a real power
  cycle (the brown-out reset flag was set, then cleared by writing 1).
* **I2C `SR`** write-1-to-clear helpers were exercised by a full I2C0
  master ↔ I2C1 slave write/read loopback.
* **SYSCFG `CR5`** behaves as a full 32-bit user scratch register.
* **WDG** requires unlock before `INTCLR`; `MIS` is set while `RIS` remains
  clear in the tested interrupt configuration.
* **IWDG** `MAX`/`WIN` accept 12-bit values only after `SR[3:0] == 0xF`; both
  registers are now modeled as 12-bit fields.
* **DMA** memory-to-memory transfers and 64-bit controller register accesses
  work. `CTL.BLOCK_TS` is **11 bits**, not the 12 bits in `TREMO.h`: bit 43
  reads zero, count 2048 transfers zero items, and 4095 transfers 2047.
  The PAC field is 11 bits and the driver rejects counts above 2047.
* **DMA status** `STATUS_TFR`/`STATUS_BLOCK` and their `MASK_*`/`CLEAR_*`
  registers work through the controller interrupt; polling after a channel
  auto-disables can miss the latched status. `RAW_TFR`/`RAW_BLOCK` sit at
  `0x2C0`/`0x2C8` and carry the same four channel bits. `STATUS_INT` at
  `0x360` reports transfer-complete in bit 0 and block-complete in bit 1.
* **DMA request-status registers** `REQ_SRC`, `REQ_DST`, `SGL_REQ_SRC`, and
  `SGL_REQ_DST` exist at the vendor offsets but read zero even while an SSP2
  TX/RX request is active; they are modeled as bare read-only registers.
* **SSP DMA** TX/RX requests route correctly through the SYSCFG mux. The RX
  request is generated on four-byte FIFO boundaries, so a one-item DMA burst
  leaves up to three bytes in the RX FIFO. Four-item bursts transfer every
  length, including lengths below four. Verified with SSP2 internal loopback.
* **DMA error status** could not be induced safely: misaligned and unmapped
  addresses either completed or stalled, and an invalid `LLP` in unmapped
  space wedged the channel. `STATUS_ERR`/`RAW_ERR`/`CLEAR_ERR` therefore
  remain unverified; the other status, mask and clear bits were verified.
* **DMA `LLP`** masks the low two address bits (descriptors are 4-byte
  aligned). Only channel 0 of each controller implements a writable `LLP`:
  `LLP1-3` read zero, ignore writes, and do not follow a descriptor chain.
  The driver rejects linked-list transfers on channels 1-3.
* **DMA `CFG`** `SRC_PER`/`DEST_PER` read back as 2-bit values, and
  `CTL` `TT_FC` read back as a 2-bit value. The upper vendor-declared bits
  read zero; the driver only uses values 0–3.
* **AFEC** ADC reference, DAC power/output, and VBAT measurement fields
  behave as modeled. With VDD = 2.96 V, the DAC produced 8.8 mV at code 0,
  0.743 V at 1024, 1.480 V at 2048, 2.220 V at 3072, and 2.960 V at 4095
  on GPIO09, confirming the rail-to-rail analog output path.
* **CRC** byte and word feeds run and are stable.

## Exceptions adopted (deliberate deviations)

* **`I2C2` kept** although the vendor SVD omits it (manual proves it).
* **`SAE` keeps interrupt `SAC:30`, `RNG` keeps none** (manual over vendor SVD).
* **EFC factory registers restored** (`CHIP_PATTERN`, `IP_TRIM_L/H`,
  `TEST_INFO_L/H`) although the manual marks them reserved — all vendor
  sources document them unanimously and they are read-only ID data.
* **SCC bits omitted** (ghost block, see above).
* **QSPI peripheral removed** (its SVD field definitions are noise; clocks,
  reset and remap bits in RCC/SYSCFG stay).
* **GPIO keeps 32×1-bit `INT_CR`/`FR` fields** instead of the SVD's 2×16-bit
  packing, matching the manual's interleaved layout.
* **Basic-timer peripherals are `BSTIMx`** (chapter + register aligned) while
  their RCC bits use the manual's `BASICTIMx` spelling.
* **`LPTIM0_INF_CLK_EN`** (not `PCLK`) and **`LPTIMx_EXT_CLK_SEL`** (not
  `EXTCLK`) follow manual/RCC-bit spellings; `SR DONE` bits carry the manual's
  `SET_` prefix.
