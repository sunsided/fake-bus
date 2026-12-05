//! A register-file chip behind the I²C, SPI and delay fakes.

use core::cell::RefCell;
use embedded_hal::delay::DelayNs;
use embedded_hal::i2c::{I2c, NoAcknowledgeSource};
use embedded_hal::spi::SpiDevice;
use fake_bus::embedded_hal::i2c::ErrorKind;
use fake_bus::{Clock, FakeDelay, FakeI2c, FakeSpi, I2cTarget, SpiTarget};

/// A chip with 4 registers, a register pointer and a clock.
struct Chip {
    /// The register file.
    registers: [u8; 4],
    /// The register pointer.
    pointer: u8,
    /// Whether the next written byte sets the pointer.
    expect_pointer: bool,
    /// Elapsed nanoseconds.
    time_ns: u64,
}

impl Chip {
    /// Creates a chip with registers `0, 1, 2, 3`.
    fn new() -> Self {
        Self {
            registers: [0, 1, 2, 3],
            pointer: 0,
            expect_pointer: false,
            time_ns: 0,
        }
    }

    /// Reads the register under the pointer and advances the pointer. Unmapped registers read 0.
    fn read_next(&mut self) -> u8 {
        let value = self
            .registers
            .get(usize::from(self.pointer))
            .copied()
            .unwrap_or(0);
        self.pointer = self.pointer.wrapping_add(1);
        value
    }

    /// Writes the register under the pointer and advances the pointer. Unmapped registers ignore it.
    fn write_next(&mut self, byte: u8) {
        if let Some(register) = self.registers.get_mut(usize::from(self.pointer)) {
            *register = byte;
        }
        self.pointer = self.pointer.wrapping_add(1);
    }
}

impl I2cTarget for Chip {
    fn address(&self) -> u8 {
        0x2A
    }

    fn start(&mut self, is_read: bool) -> bool {
        self.expect_pointer = !is_read;
        true
    }

    fn write(&mut self, byte: u8) -> bool {
        if self.expect_pointer {
            self.pointer = byte;
            self.expect_pointer = false;
        } else {
            self.write_next(byte);
        }
        true
    }

    fn read(&mut self) -> u8 {
        self.read_next()
    }
}

impl SpiTarget for Chip {
    fn select(&mut self) {
        self.expect_pointer = true;
    }

    fn transfer(&mut self, mosi: u8) -> u8 {
        if self.expect_pointer {
            self.pointer = mosi;
            self.expect_pointer = false;
            0
        } else {
            self.read_next()
        }
    }
}

impl Clock for Chip {
    fn advance_ns(&mut self, ns: u64) {
        self.time_ns = self.time_ns.saturating_add(ns);
    }
}

#[test]
fn i2c_write_then_read_returns_the_written_register() {
    let chip = RefCell::new(Chip::new());
    let mut bus = FakeI2c::new(&chip);

    bus.write(0x2A, &[2, 0xAB]).unwrap();
    let mut value = [0];
    bus.write_read(0x2A, &[2], &mut value).unwrap();

    assert_eq!(value, [0xAB]);
}

#[test]
fn i2c_unknown_address_is_nacked() {
    let chip = RefCell::new(Chip::new());
    let mut bus = FakeI2c::new(&chip);

    let result = bus.write(0x10, &[0]);

    assert_eq!(
        result,
        Err(ErrorKind::NoAcknowledge(NoAcknowledgeSource::Address))
    );
}

#[test]
fn spi_reads_consecutive_registers() {
    let chip = RefCell::new(Chip::new());
    let mut device = FakeSpi::new(&chip);
    let mut data = [0; 3];

    device
        .transaction(&mut [
            embedded_hal::spi::Operation::Write(&[1]),
            embedded_hal::spi::Operation::Read(&mut data),
        ])
        .unwrap();

    assert_eq!(data, [1, 2, 3]);
}

#[test]
fn delay_advances_the_model_clock() {
    let chip = RefCell::new(Chip::new());
    let mut delay = FakeDelay::new(&chip);

    delay.delay_ms(2);
    delay.delay_us(5);
    delay.delay_ns(7);

    assert_eq!(chip.borrow().time_ns, 2_005_007);
}
