#![no_std]
#![no_main]
use crate::debug::logger_task;
use crate::keypad::KeyPress;
use crate::keypad::keypad;
use crate::rtu_relays::RTURelays;
use embassy_executor::Spawner;
use embassy_rp::gpio::Flex;
use embassy_rp::peripherals::UART0;
use embassy_rp::uart::{BufferedInterruptHandler, BufferedUart};
use embassy_rp::{
    bind_interrupts, gpio,
    peripherals::USB,
    uart,
    usb::{Driver, InterruptHandler},
};
use embassy_sync::{blocking_mutex::raw::ThreadModeRawMutex, channel::Channel};
use embassy_time::Duration;
use embassy_time::Timer;
use gpio::{Level, Output};
use static_cell::StaticCell;

use {defmt_rtt as _, panic_probe as _};

mod debug;
mod keypad;
mod rtu_relays;

const RELAY_ON_DURATION: Duration = Duration::from_millis(100);

pub static BUTTONS: Channel<ThreadModeRawMutex, KeyPress, 16> = Channel::new();

bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => InterruptHandler<USB>;
    UART0_IRQ => BufferedInterruptHandler<UART0>;
});

#[embassy_executor::task]
async fn blinky(mut led: Output<'static>) {
    loop {
        led.toggle();
        Timer::after_secs(1).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    let driver = Driver::new(p.USB, Irqs);
    spawner.spawn(logger_task(driver)).unwrap();

    let led = Output::new(p.PIN_25, Level::Low);
    spawner.spawn(blinky(led)).unwrap();

    let mut config = uart::Config::default();
    config.baudrate = 9600;
    static TX_BUF: StaticCell<[u8; 16]> = StaticCell::new();
    let tx_buf = &mut TX_BUF.init([0; 16])[..];
    static RX_BUF: StaticCell<[u8; 16]> = StaticCell::new();
    let rx_buf = &mut RX_BUF.init([0; 16])[..];
    let uart = BufferedUart::new(p.UART0, p.PIN_0, p.PIN_1, Irqs, tx_buf, rx_buf, config);
    let rts = Output::new(p.PIN_3, Level::Low);

    let rows = [
        Flex::new(p.PIN_6),
        Flex::new(p.PIN_7),
        Flex::new(p.PIN_8),
        Flex::new(p.PIN_9),
    ];

    let cols = [
        Flex::new(p.PIN_13),
        Flex::new(p.PIN_12),
        Flex::new(p.PIN_11),
        Flex::new(p.PIN_10),
    ];

    spawner.spawn(keypad(rows, cols, BUTTONS.sender())).unwrap();

    let mut rtu_relays = RTURelays::new(uart, rts).await;
    let rx = BUTTONS.receiver();
    loop {
        let btn = rx.receive().await;

        let slave = (btn.0 / 8) + 1;
        let coil = (btn.0 % 8) as u16;

        rtu_relays.set_coil(slave, coil, true).await;
        Timer::after(RELAY_ON_DURATION).await;
        rtu_relays.set_coil(slave, coil, false).await;
    }
}
